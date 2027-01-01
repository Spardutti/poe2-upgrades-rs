use super::avoid::avoid_group;
use super::spirit_filter::spirit_group;
use super::stat_groups::{must_have_groups, sum_group};
use super::{MinSum, SearchRequest, StatIndex};
use serde_json::Value;

/// The must-have groups, the min spirit and min sum groups, then the avoid group; lines the site lacks come back.
pub(super) fn must_carry_groups(
    request: &SearchRequest,
    stats: &StatIndex,
) -> (Vec<Value>, Vec<String>) {
    let (mut groups, mut missing) = must_have_groups(&request.must_have, stats);
    let (avoid, unknown) = avoid_group(&request.avoid, stats);
    if let Some(min) = request.min_spirit {
        match spirit_group(min, stats) {
            Some(group) => groups.push(group),
            None => missing.push("+# to Spirit".to_owned()),
        }
    }
    if let Some(MinSum { template, min }) = &request.min_sum {
        match sum_group(template, *min, stats) {
            Some(group) => groups.push(group),
            None => missing.push(template.clone()),
        }
    }
    groups.extend(avoid);
    missing.extend(unknown);
    (groups, missing)
}
