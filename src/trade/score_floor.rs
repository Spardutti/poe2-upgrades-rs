use super::search::MAX_LISTINGS;
use super::search_mods::{is_own_line, weighed_mods};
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

    /// Lowers the floor until 100 items clear it; a floor low enough to hit the cap again is not used.
    fn lowered(&self, own: f64, first: SearchIds) -> Result<SearchIds, TradeError> {
        let mut best = first;
        for share in LOWER_SHARES {
            if best.total as usize >= MAX_LISTINGS {
                break;
            }
            let found = self.at(own * share)?;
            if is_capped(&found) {
                break;
            }
            best = found;
        }
        Ok(best)
    }

    fn raised(&self, own: f64, first: SearchIds) -> Result<SearchIds, TradeError> {
        let mut best = first;
        let mut floor = own;
        for _ in 0..MAX_RAISES {
            floor *= RAISE;
            let found = self.at(floor)?;
            if found.ids.is_empty() {
                break;
            }
            best = found;
            if !is_capped(&best) {
                break;
            }
        }
        Ok(best)
    }
}

/// A capped search asked again for items scoring near your own item or better; body holds the weight group first.
pub(super) fn past_site_cap(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
    body: &Value,
    found: SearchIds,
) -> Result<SearchIds, TradeError> {
    let own = own_score(request, stats);
    if !is_capped(&found) || own <= 0.0 {
        return Ok(found);
    }
    let search = FloorSearch {
        api,
        league: &request.league,
        body,
    };
    let first = search.at(own)?;
    let floored = if is_capped(&first) {
        search.raised(own, first)?
    } else {
        search.lowered(own, first)?
    };
    Ok(if floored.ids.is_empty() {
        found
    } else {
        floored
    })
}

fn is_capped(found: &SearchIds) -> bool {
    found.total >= SITE_CAP
}

/// What the site's weight group scores the item the search starts from; 0 when nothing was weighed.
fn own_score(request: &SearchRequest, stats: &StatIndex) -> f64 {
    if request.weights.is_empty() {
        return 0.0;
    }
    weighed_mods(request, stats, &request.weights)
        .mods
        .iter()
        .filter(|m| is_own_line(&request.target, &m.line))
        .filter_map(|m| {
            let value = m.value?;
            Some(request.weights.per_point(&m.line).unwrap_or(1.0 / value) * value)
        })
        .sum()
}
