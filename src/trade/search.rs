use super::lower_base::lower_base;
use super::plain_search::{plain_search, unseen};
use super::query::{Query, build_query};
use super::score_floor::past_site_cap;
use super::{
    BaseMode, Listing, ModWeights, PriceCap, ResistNeeds, SearchIds, Sellers, Sort, StatIndex,
    TradeApi, TradeError,
};
use crate::pob::{Rarity, SlotItem};
use serde::Serialize;

pub(super) const MAX_LISTINGS: usize = 100;
const FETCH_BATCH: usize = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct MinSum {
    pub template: String,
    pub min: f64,
}

#[derive(Debug)]
pub struct SearchRequest {
    pub league: String,
    pub target: SlotItem,
    pub budget: Option<PriceCap>,
    pub sellers: Sellers,
    pub max_level: Option<u8>,
    pub min_move_speed: Option<f64>,
    pub base: BaseMode,
    pub weights: ModWeights,
    /// Templates every listing must carry, at any value.
    pub must_have: Vec<String>,
    /// Templates no listing may carry, and that are never weighed.
    pub avoid: Vec<String>,
    /// Least of one mod a listing must carry, explicit and implicit added up.
    pub min_sum: Option<MinSum>,
    /// Least spirit a listing must carry, summed over the site's spirit ids.
    pub min_spirit: Option<f64>,
    /// Resistances a listing must carry to keep yours capped; those are never weighed.
    pub resist_needs: ResistNeeds,
}

/// wait_secs is set when the site rate-limited the fetches; the listings hold what came back first.
#[derive(Debug, PartialEq, Serialize)]
pub struct SearchOutcome {
    pub listings: Vec<Listing>,
    pub query_id: String,
    pub total: u32,
    pub sort: Sort,
    pub skipped_mods: Vec<String>,
    pub wait_secs: Option<u64>,
}

#[derive(Debug)]
struct Found {
    query: Query,
    sort: Sort,
    ids: SearchIds,
    wait_secs: Option<u64>,
}

/// Likeness first, Price after TooComplex (a unique goes straight to Price); fetches up to 100 in tens.
pub fn run_search(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
) -> Result<SearchOutcome, TradeError> {
    check_base_level(request)?;
    let Found {
        query,
        sort,
        ids: found,
        wait_secs: floor_wait,
    } = search(api, stats, request)?;
    check_found_some(request, &found)?;
    let (listings, wait_secs) = fetch_all(api, &found)?;
    let mut outcome = SearchOutcome {
        listings,
        query_id: found.query_id.clone(),
        total: found.total,
        sort,
        skipped_mods: query.skipped,
        wait_secs: wait_secs.or(floor_wait),
    };
    if sort == Sort::Likeness && outcome.wait_secs.is_none() && !request.weights.is_empty() {
        let plain = plain_search(api, stats, request).map(|ids| unseen(ids, &found));
        add_plain(api, plain, &mut outcome);
    }
    Ok(outcome)
}

/// A plain search that fails adds nothing; one that hits the rate limit still reports the wait.
fn add_plain(
    api: &impl TradeApi,
    plain: Result<Option<SearchIds>, TradeError>,
    outcome: &mut SearchOutcome,
) {
    match plain {
        Ok(Some(plain)) => {
            if let Ok((mut more, wait_secs)) = fetch_all(api, &plain) {
                outcome.total += plain.ids.len() as u32;
                outcome.listings.append(&mut more);
                outcome.wait_secs = wait_secs;
            }
        }
        Err(TradeError::RateLimited { wait_secs }) => outcome.wait_secs = Some(wait_secs),
        _ => {}
    }
}

/// A search pinned to a base you are too low for finds nothing, so it fails before reaching the site.
fn check_base_level(request: &SearchRequest) -> Result<(), TradeError> {
    let target = &request.target;
    let pins_base = request.base == BaseMode::Exact || target.rarity == Rarity::Unique;
    match request.max_level {
        Some(level) if pins_base && target.base_level > level => Err(TradeError::BaseAboveLevel {
            base: target.base.clone(),
            needs: target.base_level,
            level,
            lower: (target.rarity != Rarity::Unique)
                .then(|| lower_base(target, level))
                .flatten(),
        }),
        _ => Ok(()),
    }
}

/// An empty same-base search usually means nobody sells that base, which Similar gets around.
fn check_found_some(request: &SearchRequest, found: &SearchIds) -> Result<(), TradeError> {
    let target = &request.target;
    if found.total == 0 && request.base == BaseMode::Exact && target.rarity != Rarity::Unique {
        return Err(TradeError::NoSameBaseListing(target.base.clone()));
    }
    Ok(())
}

fn search(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
) -> Result<Found, TradeError> {
    if request.target.rarity != Rarity::Unique {
        let query = build_query(request, stats, Sort::Likeness)?;
        match api.search(&request.league, &query.body) {
            Ok(found) => {
                let (ids, wait_secs) = past_site_cap(api, stats, request, &query.body, found);
                return Ok(Found {
                    query,
                    sort: Sort::Likeness,
                    ids,
                    wait_secs,
                });
            }
            Err(TradeError::TooComplex) => {}
            Err(error) => return Err(error),
        }
    }
    let query = build_query(request, stats, Sort::Price)?;
    let ids = api.search(&request.league, &query.body)?;
    Ok(Found {
        query,
        sort: Sort::Price,
        ids,
        wait_secs: None,
    })
}

pub(super) fn fetch_all(
    api: &impl TradeApi,
    found: &SearchIds,
) -> Result<(Vec<Listing>, Option<u64>), TradeError> {
    let ids = &found.ids[..found.ids.len().min(MAX_LISTINGS)];
    let mut listings = Vec::new();
    for batch in ids.chunks(FETCH_BATCH) {
        match api.fetch(batch, &found.query_id) {
            Ok(fetched) => listings.extend(fetched.into_iter().map(|listing| Listing {
                query_id: found.query_id.clone(),
                ..listing
            })),
            Err(TradeError::RateLimited { wait_secs }) => return Ok((listings, Some(wait_secs))),
            Err(error) => return Err(error),
        }
    }
    Ok((listings, None))
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
