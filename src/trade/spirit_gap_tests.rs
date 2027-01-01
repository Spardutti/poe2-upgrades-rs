use super::*;
use crate::pob::Attributes;

fn spirit(total: f64, unreserved: f64) -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 500.0,
        energy_shield: 0.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp: 600.0,
        spirit: total,
        spirit_unreserved: unreserved,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        uncapped_res: [0.0; 3],
        attributes: Attributes::default(),
    }
}

#[test]
fn target_reserving_160_of_161_and_you_at_60_gives_gap_100() {
    assert_eq!(spirit_gap(&spirit(161.0, 1.0), &spirit(60.0, -30.0)), 100.0);
}

#[test]
fn you_at_170_against_160_reserved_gives_gap_0() {
    assert_eq!(spirit_gap(&spirit(200.0, 40.0), &spirit(170.0, 170.0)), 0.0);
}
