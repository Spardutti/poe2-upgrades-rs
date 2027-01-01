use super::category::trade_category;
use super::move_speed::speed_group;
use super::query::filters;
use super::search::fetch_all;
use super::stat_groups::sum_group;
use super::{SearchOutcome, SearchRequest, Sort, StatIndex, TradeApi, TradeError};
use serde_json::{Value, json};

/// The 100 cheapest listings with enough of request.min_sum, on any base of the slot.
/// The only goal search the site takes from players who are not logged in; anything wider is TooComplex.
pub fn cheapest_with_sum(
    api: &impl TradeApi,
    stats: &StatIndex,
    request: &SearchRequest,
) -> Result<SearchOutcome, TradeError> {
    let body = sum_query(stats, request)?;
    let found = api.search(&request.league, &body)?;
    let (listings, wait_secs) = fetch_all(api, &found)?;
    Ok(SearchOutcome {
        listings,
        query_id: found.query_id,
        total: found.total,
        sort: Sort::Price,
        skipped_mods: Vec::new(),
        wait_secs,
    })
}

fn sum_query(stats: &StatIndex, request: &SearchRequest) -> Result<Value, TradeError> {
    let item_type = &request.target.item_type;
    let category =
        trade_category(item_type).ok_or_else(|| TradeError::UnknownItemType(item_type.clone()))?;
    let sum = request
        .min_sum
        .as_ref()
        .and_then(|sum| sum_group(&sum.template, sum.min, stats))
        .ok_or(TradeError::TooComplex)?;
    let groups: Vec<Value> = std::iter::once(sum)
        .chain(request.min_move_speed.map(speed_group))
        .collect();
    let mut filters = filters(category, request);
    if let Some(filters) = filters.as_object_mut() {
        filters.remove("equipment_filters");
    }
    Ok(json!({
        "query": {
            "status": { "option": request.sellers.status_option() },
            "stats": groups,
            "filters": filters,
        },
        "sort": { "price": "asc" }
    }))
}

#[cfg(test)]
#[path = "sum_search_tests.rs"]
mod tests;
