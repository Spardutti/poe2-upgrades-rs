use crate::pob::{Rarity, SlotItem};
use serde::Deserialize;

/// PoB reads a rare's base from the line after its name, so the name must differ from the base.
const BLANK_RARE_NAME: &str = "Upgrade Search";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UniqueMode {
    Copies,
    Rares,
}

pub fn apply_unique_mode(target: &mut SlotItem, mode: UniqueMode) {
    if mode == UniqueMode::Copies || target.rarity != Rarity::Unique {
        return;
    }
    target.rarity = Rarity::Rare;
    target.name = BLANK_RARE_NAME.to_owned();
    target.explicits.clear();
    if target.item_type == "Amulet" {
        target
            .implicits
            .retain(|line| !line.starts_with("Grants Skill: "));
    }
}

#[cfg(test)]
#[path = "unique_mode_tests.rs"]
mod tests;
