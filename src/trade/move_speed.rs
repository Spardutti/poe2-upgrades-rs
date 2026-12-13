use super::stat_index::ModKind;
use super::{Listing, StatIndex};
use crate::pob::SlotItem;
use serde::Serialize;
use serde_json::{Value, json};

const SPEED_SUFFIX: &str = "% increased Movement Speed";

/// A listing with less "increased Movement Speed" than the boots you wear.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SpeedDrop {
    pub listing: f64,
    pub yours: f64,
}

pub fn item_move_speed(item: &SlotItem) -> f64 {
    sum_speed(item.implicits.iter().chain(&item.explicits))
}

pub(crate) fn listing_move_speed(listing: &Listing) -> f64 {
    sum_speed(
        listing
            .enchants
            .iter()
            .chain(&listing.runes)
            .chain(&listing.implicits)
            .chain(&listing.explicits),
    )
}

pub(crate) fn speed_drop(listing: &Listing, yours: f64) -> Option<SpeedDrop> {
    let speed = listing_move_speed(listing);
    (speed < yours).then_some(SpeedDrop {
        listing: speed,
        yours,
    })
}

/// A stat group asking for at least min speed; None when the site has no such stat.
pub(crate) fn speed_group(stats: &StatIndex, min: f64) -> Option<Value> {
    let ids = stats.find(ModKind::Explicit, &speed_line(min))?;
    let filters: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "id": id, "value": { "min": min } }))
        .collect();
    Some(json!({ "type": "count", "value": { "min": 1 }, "filters": filters }))
}

pub(crate) fn speed_line(speed: f64) -> String {
    format!("{speed}{SPEED_SUFFIX}")
}

fn sum_speed<'a>(lines: impl Iterator<Item = &'a String>) -> f64 {
    lines
        .filter_map(|line| line.strip_suffix(SPEED_SUFFIX)?.parse::<f64>().ok())
        .sum()
}

#[cfg(test)]
#[path = "move_speed_tests.rs"]
mod tests;
