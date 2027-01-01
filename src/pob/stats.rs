use serde::{Deserialize, Serialize};

/// The numbers PoB shows in its sidebar for the build's main skill.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildStats {
    pub combined_dps: f64,
    pub life: f64,
    #[serde(default)]
    pub energy_shield: f64,
    #[serde(default)]
    pub mana: f64,
    #[serde(default)]
    pub evasion: f64,
    #[serde(default)]
    pub armour: f64,
    /// PoB's MovementSpeedMod: 1.2 is 20% increased movement speed.
    #[serde(default = "no_speed_change")]
    pub movement_speed_mod: f64,
    pub fire_res: f64,
    pub cold_res: f64,
    pub lightning_res: f64,
    pub chaos_res: f64,
    /// Fire, cold and lightning before the cap.
    #[serde(default)]
    pub uncapped_res: [f64; 3],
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

fn no_speed_change() -> f64 {
    1.0
}

/// The character's totals as its sidebar shows them; movement_speed is the % increase, 20.0 for 20%.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CharacterStats {
    pub life: f64,
    pub energy_shield: f64,
    pub mana: f64,
    pub spirit: f64,
    pub spirit_unreserved: f64,
    pub evasion: f64,
    pub armour: f64,
    pub movement_speed: f64,
    pub fire_res: f64,
    pub cold_res: f64,
    pub lightning_res: f64,
    pub chaos_res: f64,
}

impl From<&BuildStats> for CharacterStats {
    fn from(stats: &BuildStats) -> Self {
        Self {
            life: stats.life,
            energy_shield: stats.energy_shield,
            mana: stats.mana,
            spirit: stats.spirit,
            spirit_unreserved: stats.spirit_unreserved,
            evasion: stats.evasion,
            armour: stats.armour,
            movement_speed: ((stats.movement_speed_mod - 1.0) * 1000.0).round() / 10.0,
            fire_res: stats.fire_res,
            cold_res: stats.cold_res,
            lightning_res: stats.lightning_res,
            chaos_res: stats.chaos_res,
        }
    }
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
    /// Every slot the item may go in, of both weapon sets; slots holds only those of the set in use.
    pub fits: Vec<String>,
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
