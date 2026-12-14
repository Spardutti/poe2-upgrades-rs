use super::query::build_plain_query;
use super::search::MAX_LISTINGS;
use super::{SearchIds, SearchRequest, StatIndex, TradeApi};
use std::collections::HashSet;

pub(super) const MAX_PLAIN_EXTRA: usize = 30;

/// The same search weighing each mod 1/value, minus ids the first search fetched; None when it adds none or fails.
pub(super) fn plain_ids(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
    first: &SearchIds,
) -> Option<SearchIds> {
    let query = build_plain_query(request, stats).ok()?;
    let mut found = api.search(&request.league, &query.body).ok()?;
    let fetched: HashSet<&String> = first.ids.iter().take(MAX_LISTINGS).collect();
    found.ids.retain(|id| !fetched.contains(id));
    found.ids.truncate(MAX_PLAIN_EXTRA);
    (!found.ids.is_empty()).then_some(found)
}
