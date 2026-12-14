use super::ModWeights;
use super::target_mods::TargetMods;
use serde_json::{Value, json};

/// Each mod weighs what PoB says a point is worth, else 1/target value so a match on it scores 1.
pub(super) fn weight_group(mods: &TargetMods, weights: &ModWeights) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| {
            let weight = weights
                .per_point(&m.line)
                .unwrap_or_else(|| m.value.map_or(1.0, |value| 1.0 / value));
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
        .flat_map(|m| m.ids.iter())
        .map(|id| json!({ "id": id }))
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
