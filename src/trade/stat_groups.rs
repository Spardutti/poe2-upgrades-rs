use super::site_wording::{site_factor, site_filter};
use super::stat_index::ModKind;
use super::target_mods::TargetMods;
use super::{ModWeights, StatIndex};
use serde_json::{Value, json};

/// Each mod weighs what PoB says a point is worth, else 1/target value so a match on it scores 1.
pub(super) fn weight_group(mods: &TargetMods, weights: &ModWeights) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| {
            let weight = weights
                .per_point(&m.line)
                .unwrap_or_else(|| m.value.map_or(1.0, |value| 1.0 / value))
                / site_factor(&m.line);
            m.ids
                .iter()
                .map(move |id| json!({ "id": id, "value": { "weight": weight } }))
        })
        .collect();
    json!({ "type": "weight", "filters": filters })
}

pub(super) fn count_group(mods: &TargetMods) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| m.ids.iter().map(|id| site_filter(id, &m.line)))
        .collect();
    json!({ "type": "count", "value": { "min": mods.mods.len().min(2) }, "filters": filters })
}

/// One group per required mod, so a listing must carry it (any of its ids) to show.
pub(super) fn required_groups(mods: &TargetMods) -> impl Iterator<Item = Value> + '_ {
    mods.mods.iter().filter(|m| m.required).map(|m| {
        let filters: Vec<Value> = m.ids.iter().map(|id| json!({ "id": id })).collect();
        json!({ "type": "count", "value": { "min": 1 }, "filters": filters })
    })
}

/// Listings whose explicit and implicit lines of one mod add up to min; None when the site lacks the mod.
pub(super) fn sum_group(line: &str, min: f64, stats: &StatIndex) -> Option<Value> {
    let filters: Vec<Value> = [ModKind::Explicit, ModKind::Implicit]
        .into_iter()
        .filter_map(|kind| stats.find(kind, line))
        .flatten()
        .map(|id| json!({ "id": id, "value": { "weight": 1.0 / site_factor(line) } }))
        .collect();
    (!filters.is_empty())
        .then(|| json!({ "type": "weight", "value": { "min": min }, "filters": filters }))
}

/// One group per must-have template, explicit or implicit, so a listing must carry it at any value; templates the site lacks come back.
pub(super) fn must_have_groups(
    must_have: &[String],
    stats: &StatIndex,
) -> (Vec<Value>, Vec<String>) {
    let mut groups = Vec::new();
    let mut missing = Vec::new();
    for shape in must_have {
        let filters: Vec<Value> = [ModKind::Explicit, ModKind::Implicit]
            .into_iter()
            .filter_map(|kind| stats.find(kind, shape))
            .flatten()
            .map(|id| site_filter(id, shape))
            .collect();
        if filters.is_empty() {
            missing.push(shape.clone());
        } else {
            groups.push(json!({ "type": "count", "value": { "min": 1 }, "filters": filters }));
        }
    }
    (groups, missing)
}
