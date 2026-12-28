use super::StatIndex;
use super::stat_index::ModKind;
use crate::pob::SlotItem;
use serde_json::{Value, json};

pub fn item_spirit(item: &SlotItem) -> f64 {
    spirit_in(
        item.enchants
            .iter()
            .chain(&item.runes)
            .chain(&item.implicits)
            .chain(&item.explicits),
    )
}

fn spirit_in<'a>(lines: impl Iterator<Item = &'a String>) -> f64 {
    lines
        .filter_map(|line| line.strip_prefix('+')?.strip_suffix(" to Spirit"))
        .filter_map(|amount| amount.parse::<f64>().ok())
        .sum()
}

pub fn min_item_spirit(yours: Option<&SlotItem>, needed: f64) -> f64 {
    yours.map_or(0.0, item_spirit) + needed
}

/// Least explicit and implicit spirit, all the site filter sums, that keeps your skills on; None when free spirit covers it.
pub fn spirit_to_keep(worn: Option<&SlotItem>, spirit_free: f64) -> Option<f64> {
    let on_item = worn.map_or(0.0, |item| {
        spirit_in(item.implicits.iter().chain(&item.explicits))
    });
    let keep = on_item - spirit_free.max(0.0);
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
