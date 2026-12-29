use super::Listing;
use crate::pob::SlotItem;
use serde::Serialize;
use serde_json::{Value, json};

const SPEED_SUFFIX: &str = "% increased Movement Speed";
/// The trade site's total over every source: explicit, rune, corruption, fractured and the rest.
const TOTAL_SPEED: &str = "pseudo.pseudo_increased_movement_speed";

/// A listing with less "increased Movement Speed" than the boots you wear.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SpeedDrop {
    pub listing: f64,
    pub yours: f64,
}

pub fn item_move_speed(item: &SlotItem) -> f64 {
    sum_speed(
        item.enchants
            .iter()
            .chain(&item.runes)
            .chain(&item.implicits)
            .chain(&item.explicits),
    )
}

/// Your runes go into the listing too, so it only has to bring the rest.
pub fn speed_beyond_your_runes(yours: f64, worn: &SlotItem) -> f64 {
    yours - sum_speed(worn.runes.iter())
}

pub(crate) fn listing_move_speed(listing: &Listing) -> f64 {
    sum_speed(
        listing
            .enchants
            .iter()
            .chain(listing.counted_runes())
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

pub(crate) fn speed_group(min: f64) -> Value {
    json!({ "type": "and", "filters": [{ "id": TOTAL_SPEED, "value": { "min": min } }] })
}

fn sum_speed<'a>(lines: impl Iterator<Item = &'a String>) -> f64 {
    lines
        .filter_map(|line| line.strip_suffix(SPEED_SUFFIX)?.parse::<f64>().ok())
        .sum()
}

#[cfg(test)]
#[path = "move_speed_tests.rs"]
mod tests;
