use super::query::build_plain_query;
use super::search::MAX_LISTINGS;
use super::{SearchIds, SearchRequest, StatIndex, TradeApi, TradeError};
use std::collections::HashSet;

pub(super) const MAX_PLAIN_EXTRA: usize = 30;

/// The target searched again with each mod weighed 1/value.
pub(super) fn plain_search(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
) -> Result<SearchIds, TradeError> {
    let query = build_plain_query(request, stats)?;
    api.search(&request.league, &query.body)
}

/// The plain ids the first search did not fetch, at most MAX_PLAIN_EXTRA; None when there are none.
pub(super) fn unseen(mut plain: SearchIds, first: &SearchIds) -> Option<SearchIds> {
    let fetched: HashSet<&String> = first.ids.iter().take(MAX_LISTINGS).collect();
    plain.ids.retain(|id| !fetched.contains(id));
    plain.ids.truncate(MAX_PLAIN_EXTRA);
    (!plain.ids.is_empty()).then_some(plain)
}
