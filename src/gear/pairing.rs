use crate::pob::{GearSlot, SlotItem};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    Scored,
    /// PoB counts your main weapon set only.
    SwapOnly,
    /// The target has more jewels than your tree has sockets.
    NoSocket,
    Locked,
}

/// Your slot next to the target's; jewels pair by order, so the two slot names can differ.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SlotPair {
    pub slot: String,
    pub target_slot: String,
    pub yours: Option<SlotItem>,
    pub target: Option<SlotItem>,
    pub placement: Placement,
}

/// Same-named slots pair; your n-th jewel socket pairs with the target's n-th jewel.
pub fn pair_gear(yours: Vec<GearSlot>, target: Vec<GearSlot>) -> Vec<SlotPair> {
    let (your_jewels, your_gear): (Vec<_>, Vec<_>) = yours.into_iter().partition(is_jewel);
    let (target_jewels, mut target_gear): (Vec<_>, Vec<_>) = target.into_iter().partition(is_jewel);
    let mut pairs: Vec<SlotPair> = your_gear
        .into_iter()
        .map(|slot| {
            let theirs = target_gear
                .iter()
                .position(|t| t.slot == slot.slot)
                .and_then(|at| target_gear.swap_remove(at).item);
            named_pair(slot, theirs)
        })
        .collect();
    pairs.extend(jewel_pairs(your_jewels, target_jewels));
    pairs
}

fn named_pair(slot: GearSlot, target: Option<SlotItem>) -> SlotPair {
    let placement = if slot.locked {
        Placement::Locked
    } else if slot.slot.ends_with(" Swap") {
        Placement::SwapOnly
    } else {
        Placement::Scored
    };
    SlotPair {
        target_slot: slot.slot.clone(),
        slot: slot.slot,
        yours: slot.item,
        target,
        placement,
    }
}

fn jewel_pairs(yours: Vec<GearSlot>, target: Vec<GearSlot>) -> Vec<SlotPair> {
    let mut theirs = target.into_iter().filter(|slot| slot.item.is_some());
    let mut pairs: Vec<SlotPair> = yours
        .into_iter()
        .map(|socket| {
            let jewel = theirs.next();
            SlotPair {
                target_slot: jewel
                    .as_ref()
                    .map_or(socket.slot.clone(), |j| j.slot.clone()),
                slot: socket.slot,
                yours: socket.item,
                target: jewel.and_then(|j| j.item),
                placement: Placement::Scored,
            }
        })
        .collect();
    // The target's node id may be one of your sockets, already paired above.
    pairs.extend(theirs.map(|jewel| SlotPair {
        slot: format!("{} (target)", jewel.slot),
        target_slot: jewel.slot,
        yours: None,
        target: jewel.item,
        placement: Placement::NoSocket,
    }));
    pairs
}

fn is_jewel(slot: &GearSlot) -> bool {
    slot.slot.starts_with("Jewel ")
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;
