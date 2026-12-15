use serde::{Deserialize, Serialize};

/// The numbers PoB shows in its sidebar for the build's main skill.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildStats {
    pub combined_dps: f64,
    pub life: f64,
    #[serde(default)]
    pub energy_shield: f64,
    pub fire_res: f64,
    pub cold_res: f64,
    pub lightning_res: f64,
    pub chaos_res: f64,
    pub total_ehp: f64,
    #[serde(default)]
    pub spirit: f64,
    pub spirit_unreserved: f64,
    pub missing_fire_res: f64,
    pub missing_cold_res: f64,
    pub missing_lightning_res: f64,
    pub missing_chaos_res: f64,
    pub chaos_immune: bool,
    #[serde(default)]
    pub attributes: Attributes,
}

/// Str, Dex and Int, and the most of each that any worn item or gem asks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Attributes {
    pub str: u32,
    pub dex: u32,
    pub int: u32,
    pub req_str: u32,
    pub req_dex: u32,
    pub req_int: u32,
}

/// The build's stats with one item swapped into one slot it fits.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotTrial {
    pub slot: String,
    pub replacing: Option<String>,
    pub stats: BuildStats,
}

/// The build as it is, then once per slot the item fits.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemTrial {
    pub before: BuildStats,
    pub slots: Vec<SlotTrial>,
}
