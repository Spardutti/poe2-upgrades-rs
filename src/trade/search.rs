use super::lower_base::lower_base;
use super::plain_search::plain_ids;
use super::query::{Query, build_query};
use super::{
    BaseMode, Listing, ModWeights, PriceCap, SearchIds, Sellers, Sort, StatIndex, TradeApi,
    TradeError,
};
use crate::pob::{Rarity, SlotItem};
use serde::Serialize;

pub(super) const MAX_LISTINGS: usize = 100;
const FETCH_BATCH: usize = 10;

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

/// Likeness first, Price after TooComplex (a unique goes straight to Price); fetches up to 100 in tens.
pub fn run_search(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
) -> Result<SearchOutcome, TradeError> {
    check_base_level(request)?;
    let (query, sort, found) = search(api, stats, request)?;
    check_found_some(request, &found)?;
    let (mut listings, wait_secs) = fetch_all(api, &found)?;
    if sort == Sort::Likeness && wait_secs.is_none() && !request.weights.is_empty() {
        listings.append(&mut plain_listings(api, stats, request, &found));
    }
    Ok(SearchOutcome {
        listings,
        query_id: found.query_id,
        total: found.total,
        sort,
        skipped_mods: query.skipped,
        wait_secs,
    })
}

/// A failed or rate-limited plain search adds nothing; the first search's listings still stand.
fn plain_listings(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
    first: &SearchIds,
) -> Vec<Listing> {
    plain_ids(api, stats, request, first)
        .and_then(|plain| fetch_all(api, &plain).ok())
        .map(|(listings, _)| listings)
        .unwrap_or_default()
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
) -> Result<(Query, Sort, SearchIds), TradeError> {
    if request.target.rarity != Rarity::Unique {
        let query = build_query(request, stats, Sort::Likeness)?;
        match api.search(&request.league, &query.body) {
            Ok(found) => return Ok((query, Sort::Likeness, found)),
            Err(TradeError::TooComplex) => {}
            Err(error) => return Err(error),
        }
    }
    let query = build_query(request, stats, Sort::Price)?;
    let found = api.search(&request.league, &query.body)?;
    Ok((query, Sort::Price, found))
}

fn fetch_all(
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
