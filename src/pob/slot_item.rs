use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Relic,
}

/// The item a build wears in one slot, as PoB reads it; mod lines carry their rolled values.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SlotItem {
    pub rarity: Rarity,
    pub name: String,
    pub base: String,
    /// The level the base itself asks for, before any mod raises it.
    pub base_level: u8,
    pub item_type: String,
    pub enchants: Vec<String>,
    pub runes: Vec<String>,
    #[serde(skip_serializing)]
    pub sockets: usize,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
    /// Every base of the same type and subtype, the item's own included.
    pub same_kind_bases: Vec<BaseChoice>,
    /// PoB's defence subtype, like "Armour/Evasion"; None for jewellery and most weapons.
    pub sub_type: Option<String>,
    pub item_level: Option<u32>,
    pub defences: ItemDefences,
    pub requirements: ItemRequirements,
}

impl SlotItem {
    #[cfg(test)]
    pub(crate) fn for_test(name: &str) -> Self {
        Self {
            rarity: Rarity::Rare,
            name: name.to_owned(),
            base: "Topaz Ring".to_owned(),
            base_level: 1,
            item_type: "Ring".to_owned(),
            enchants: Vec::new(),
            runes: Vec::new(),
            sockets: 0,
            implicits: Vec::new(),
            explicits: Vec::new(),
            same_kind_bases: Vec::new(),
            sub_type: None,
            item_level: None,
            defences: ItemDefences::default(),
            requirements: ItemRequirements::default(),
        }
    }
}

/// The item's own defences as its tooltip shows them; 0 when it has none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDefences {
    pub armour: f64,
    pub evasion: f64,
    pub energy_shield: f64,
}

/// What the item asks of the character, after its own mods; 0 when it asks nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ItemRequirements {
    pub level: u32,
    pub str: u32,
    pub dex: u32,
    pub int: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BaseChoice {
    pub name: String,
    pub level: u8,
}

#[cfg(test)]
#[path = "slot_item_tests.rs"]
mod tests;
