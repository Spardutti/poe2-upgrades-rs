use super::StatIndex;
use super::stat_index::{ModKind, template};
use crate::pob::SlotItem;
use serde_json::{Value, json};

/// The target without its avoided lines, so they are neither searched nor weighed.
pub(super) fn without_avoided(target: &SlotItem, avoid: &[String]) -> SlotItem {
    let kept = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .filter(|line| !avoid.contains(&template(line)))
            .cloned()
            .collect()
    };
    SlotItem {
        implicits: kept(&target.implicits),
        explicits: kept(&target.explicits),
        ..target.clone()
    }
}

/// One not group of every avoided template's ids; templates the site lacks come back.
pub(super) fn avoid_group(avoid: &[String], stats: &StatIndex) -> (Option<Value>, Vec<String>) {
    let mut filters = Vec::new();
    let mut missing = Vec::new();
    for shape in avoid {
        match stats.find(ModKind::Explicit, shape) {
            Some(ids) => filters.extend(ids.iter().map(|id| json!({ "id": id }))),
            None => missing.push(shape.clone()),
        }
    }
    let group = (!filters.is_empty()).then(|| json!({ "type": "not", "filters": filters }));
    (group, missing)
}
