use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Relic,
}

/// The item a build wears in one slot, as PoB reads it; mod lines carry their rolled values.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotItem {
    pub rarity: Rarity,
    pub name: String,
    pub base: String,
    pub item_type: String,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
}
