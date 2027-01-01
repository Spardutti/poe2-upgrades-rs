use super::StatIndex;
use super::site_wording::site_filter;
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

/// One not group of every avoided template's explicit and implicit ids; templates the site lacks come back.
pub(super) fn avoid_group(avoid: &[String], stats: &StatIndex) -> (Option<Value>, Vec<String>) {
    let mut filters = Vec::new();
    let mut missing = Vec::new();
    for shape in avoid {
        let ids: Vec<&String> = [ModKind::Explicit, ModKind::Implicit]
            .into_iter()
            .filter_map(|kind| stats.find(kind, shape))
            .flatten()
            .collect();
        if ids.is_empty() {
            missing.push(shape.clone());
        }
        filters.extend(ids.into_iter().map(|id| site_filter(id, shape)));
    }
    let group = (!filters.is_empty()).then(|| json!({ "type": "not", "filters": filters }));
    (group, missing)
}
