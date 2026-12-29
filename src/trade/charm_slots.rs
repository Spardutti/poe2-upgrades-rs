use super::Listing;
use crate::pob::SlotItem;
use serde::Serialize;

/// A listed belt that opens more or fewer charm slots than the belt you wear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CharmSlotChange {
    pub listing: u32,
    pub yours: u32,
}

pub fn item_charm_slots(item: &SlotItem) -> u32 {
    sum_slots([
        &item.enchants,
        &item.runes,
        &item.implicits,
        &item.explicits,
    ])
}

pub(crate) fn charm_slot_change(listing: &Listing, yours: u32) -> Option<CharmSlotChange> {
    let listing = sum_slots([
        &listing.enchants,
        listing.counted_runes(),
        &listing.implicits,
        &listing.explicits,
    ]);
    (listing != yours).then_some(CharmSlotChange { listing, yours })
}

fn sum_slots(mods: [&Vec<String>; 4]) -> u32 {
    mods.into_iter()
        .flatten()
        .filter_map(|line| slots_in(line))
        .sum()
}

/// "Has 2 Charm Slots" and "+1 Charm Slot" read 2 and 1.
fn slots_in(line: &str) -> Option<u32> {
    let amount = line
        .strip_suffix(" Charm Slots")
        .or_else(|| line.strip_suffix(" Charm Slot"))?;
    let amount = amount.strip_prefix("Has ").unwrap_or(amount);
    amount.strip_prefix('+').unwrap_or(amount).parse().ok()
}

#[cfg(test)]
#[path = "charm_slots_tests.rs"]
mod tests;
