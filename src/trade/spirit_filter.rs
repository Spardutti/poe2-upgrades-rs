use super::StatIndex;
use super::stat_groups::sum_group;
use crate::pob::SlotItem;
use serde_json::Value;

/// Explicit and implicit spirit, which is all the site filter sums.
fn item_spirit(item: &SlotItem) -> f64 {
    item.implicits
        .iter()
        .chain(&item.explicits)
        .filter_map(|line| line.strip_prefix('+')?.strip_suffix(" to Spirit"))
        .filter_map(|amount| amount.parse::<f64>().ok())
        .sum()
}

pub fn min_item_spirit(yours: Option<&SlotItem>, needed: f64) -> f64 {
    yours.map_or(0.0, item_spirit) + needed
}

/// Least spirit that keeps your skills on; None when your free spirit covers losing all of it.
pub fn spirit_to_keep(worn: Option<&SlotItem>, spirit_free: f64) -> Option<f64> {
    let keep = min_item_spirit(worn, -spirit_free.max(0.0));
    (keep > 0.0).then_some(keep)
}

pub(crate) fn spirit_group(min: f64, stats: &StatIndex) -> Option<Value> {
    sum_group("# to Spirit", min, stats)
}

#[cfg(test)]
#[path = "spirit_filter_tests.rs"]
mod tests;
