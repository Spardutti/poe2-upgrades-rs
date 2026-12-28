use super::StatIndex;
use super::stat_index::ModKind;
use crate::pob::SlotItem;
use serde_json::{Value, json};

pub fn item_spirit(item: &SlotItem) -> f64 {
    item.enchants
        .iter()
        .chain(&item.runes)
        .chain(&item.implicits)
        .chain(&item.explicits)
        .filter_map(|line| line.strip_prefix('+')?.strip_suffix(" to Spirit"))
        .filter_map(|amount| amount.parse::<f64>().ok())
        .sum()
}

pub fn min_item_spirit(yours: Option<&SlotItem>, needed: f64) -> f64 {
    yours.map_or(0.0, item_spirit) + needed
}

/// Least spirit a swap must carry so your skills stay on; None when your free spirit covers losing all of it.
pub fn spirit_to_keep(worn: Option<&SlotItem>, spirit_free: f64) -> Option<f64> {
    let keep = worn.map_or(0.0, item_spirit) - spirit_free.max(0.0);
    (keep > 0.0).then_some(keep)
}

pub(crate) fn spirit_group(min: f64, stats: &StatIndex) -> Option<Value> {
    let filters: Vec<Value> = [ModKind::Explicit, ModKind::Implicit]
        .into_iter()
        .filter_map(|kind| stats.find(kind, "+1 to Spirit"))
        .flatten()
        .map(|id| json!({ "id": id, "value": { "weight": 1 } }))
        .collect();
    (!filters.is_empty())
        .then(|| json!({ "type": "weight", "value": { "min": min }, "filters": filters }))
}

#[cfg(test)]
#[path = "spirit_filter_tests.rs"]
mod tests;
