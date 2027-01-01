use super::search::MAX_LISTINGS;
use super::search_mods::weighed_mods;
use super::site_wording::site_factor;
use super::target_mods::read_target_mods;
use super::{SearchIds, SearchRequest, StatIndex, TradeApi, TradeError};
use serde_json::{Value, json};

/// Weighted searches never report more than 2000 matches, and the best items may be past them.
const SITE_CAP: u32 = 2000;
const LOWER_SHARES: [f64; 2] = [0.9, 0.75];
const RAISE: f64 = 1.2;
const MAX_RAISES: usize = 3;

#[derive(Debug)]
struct FloorSearch<'a, A: TradeApi> {
    api: &'a A,
    league: &'a str,
    body: &'a Value,
}

impl<A: TradeApi> FloorSearch<'_, A> {
    fn at(&self, floor: f64) -> Result<SearchIds, TradeError> {
        let mut body = self.body.clone();
        body["query"]["stats"][0]["value"] = json!({ "min": floor });
        self.api.search(self.league, &body)
    }

    fn climb(&self, own: f64, best: &mut SearchIds) -> Result<(), TradeError> {
        let first = self.at(own)?;
        if is_capped(&first) {
            *best = first;
            self.raise(own, best)
        } else {
            self.lower(own, first, best)
        }
    }

    /// Lowers the floor until 100 items clear it; a floor low enough to hit the cap again is not used.
    fn lower(&self, own: f64, first: SearchIds, best: &mut SearchIds) -> Result<(), TradeError> {
        let mut total = first.total;
        keep_found(first, best);
        for share in LOWER_SHARES {
            if total as usize >= MAX_LISTINGS {
                break;
            }
            let found = self.at(own * share)?;
            if is_capped(&found) {
                break;
            }
            total = found.total;
            keep_found(found, best);
        }
        Ok(())
    }

    /// Raises the floor past the cap, then halves back toward it while fewer than 100 items clear it.
    fn raise(&self, own: f64, best: &mut SearchIds) -> Result<(), TradeError> {
        let mut capped_at = own;
        let mut cleared_at = None;
        for _ in 0..MAX_RAISES {
            let floor = cleared_at.map_or(capped_at * RAISE, |high| (capped_at + high) / 2.0);
            let found = self.at(floor)?;
            if is_capped(&found) {
                capped_at = floor;
                if is_capped(best) {
                    *best = found;
                }
                continue;
            }
            cleared_at = Some(floor);
            let enough = found.total as usize >= MAX_LISTINGS;
            keep_found(found, best);
            if enough {
                break;
            }
        }
        Ok(())
    }
}

fn keep_found(found: SearchIds, best: &mut SearchIds) {
    if !found.ids.is_empty() {
        *best = found;
    }
}

/// A capped search asked again for items scoring near your own item or better; body holds the weight group first.
/// A floor search that fails keeps the best search so far, with the wait when it was the rate limit.
pub(super) fn past_site_cap(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
    body: &Value,
    found: SearchIds,
) -> (SearchIds, Option<u64>) {
    let own = own_score(request, stats);
    if !is_capped(&found) || own <= 0.0 {
        return (found, None);
    }
    let search = FloorSearch {
        api,
        league: &request.league,
        body,
    };
    let mut best = found;
    match search.climb(own, &mut best) {
        Err(TradeError::RateLimited { wait_secs }) => (best, Some(wait_secs)),
        _ => (best, None),
    }
}

fn is_capped(found: &SearchIds) -> bool {
    found.total >= SITE_CAP
}

/// What the site's weight group scores the item the search starts from; 0 when nothing was weighed.
fn own_score(request: &SearchRequest, stats: &StatIndex) -> f64 {
    if request.weights.is_empty() {
        return 0.0;
    }
    let worn = read_target_mods(&request.target, stats).mods;
    weighed_mods(request, stats, &request.weights)
        .mods
        .iter()
        .filter_map(|searched| {
            let worn = worn.iter().find(|own| own.ids == searched.ids)?;
            let own = worn.value? * site_factor(&worn.line) / site_factor(&searched.line);
            let per_point = request.weights.per_point(&searched.line);
            Some(per_point.or_else(|| Some(1.0 / searched.value?))? * own)
        })
        .sum()
}
