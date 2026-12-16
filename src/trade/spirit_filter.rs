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

pub(crate) fn spirit_group(min: f64, stats: &StatIndex) -> Option<Value> {
    let ids = stats.find(ModKind::Explicit, "+1 to Spirit")?;
    let filters: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "id": id, "value": { "weight": 1 } }))
        .collect();
    Some(json!({ "type": "weight", "value": { "min": min }, "filters": filters }))
}

#[cfg(test)]
#[path = "spirit_filter_tests.rs"]
mod tests;
