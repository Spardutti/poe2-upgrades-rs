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
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
    /// Every base of the same type and subtype, the item's own included.
    pub same_kind_bases: Vec<BaseChoice>,
    /// PoB's defence subtype, like "Armour/Evasion"; None for jewellery and most weapons.
    pub sub_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BaseChoice {
    pub name: String,
    pub level: u8,
}
