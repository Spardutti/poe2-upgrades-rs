use super::*;

const KAELIS: &str = r#"{"combined_dps":1,"life":2104,"energy_shield":1320,"mana":980,"evasion":1850,"armour":0,"movement_speed_mod":1.2,"fire_res":61,"cold_res":75,"lightning_res":52,"chaos_res":-12,"total_ehp":7,"spirit":119,"spirit_unreserved":19,"missing_fire_res":14,"missing_cold_res":0,"missing_lightning_res":23,"missing_chaos_res":87,"chaos_immune":false}"#;

fn kaelis() -> BuildStats {
    serde_json::from_str(KAELIS).unwrap()
}

#[test]
fn kaelis_totals_carry_over_to_character_stats() {
    let expected = CharacterStats {
        life: 2104.0,
        energy_shield: 1320.0,
        mana: 980.0,
        spirit: 119.0,
        spirit_unreserved: 19.0,
        evasion: 1850.0,
        armour: 0.0,
        movement_speed: 20.0,
        fire_res: 61.0,
        cold_res: 75.0,
        lightning_res: 52.0,
        chaos_res: -12.0,
    };
    assert_eq!(CharacterStats::from(&kaelis()), expected);
}

#[test]
fn a_speed_mod_of_0_9_reads_as_minus_10_percent() {
    let slowed = BuildStats {
        movement_speed_mod: 0.9,
        ..kaelis()
    };

    assert_eq!(CharacterStats::from(&slowed).movement_speed, -10.0);
}

#[test]
fn a_speed_mod_of_1_333_rounds_to_33_3_percent() {
    let fast = BuildStats {
        movement_speed_mod: 1.333,
        ..kaelis()
    };

    assert_eq!(CharacterStats::from(&fast).movement_speed, 33.3);
}
