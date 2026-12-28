use super::{UniqueMode, apply_unique_mode};
use crate::pob::{Rarity, SlotItem};

#[derive(Debug)]
pub struct SlotItems {
    pub worn: Option<SlotItem>,
    pub target: Option<SlotItem>,
}

/// Yours, unless the target's unique is to be copied, your slot is empty, or it is a swap slot, which is never scored.
pub fn start_item(items: SlotItems, slot: &str, mode: UniqueMode) -> Option<SlotItem> {
    let SlotItems { worn, target } = items;
    let copies = mode == UniqueMode::Copies
        && target
            .as_ref()
            .is_some_and(|item| item.rarity == Rarity::Unique);
    if copies {
        return target;
    }
    let mut start = if slot.ends_with(" Swap") {
        target.or(worn)
    } else {
        worn.or(target)
    }?;
    apply_unique_mode(&mut start, UniqueMode::Rares);
    Some(start)
}

#[cfg(test)]
#[path = "start_item_tests.rs"]
mod tests;
