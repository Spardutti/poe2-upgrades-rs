use super::*;

#[test]
fn energy_shield_gives_es_min_1_ar_max_0_ev_max_0() {
    assert_eq!(
        defence_filters("Energy Shield"),
        Some(json!({ "ar": { "max": 0 }, "ev": { "max": 0 }, "es": { "min": 1 } }))
    );
}

#[test]
fn armour_evasion_gives_ar_min_1_ev_min_1_es_max_0() {
    assert_eq!(
        defence_filters("Armour/Evasion"),
        Some(json!({ "ar": { "min": 1 }, "ev": { "min": 1 }, "es": { "max": 0 } }))
    );
}

#[test]
fn armour_evasion_energy_shield_gives_all_three_min_1() {
    assert_eq!(
        defence_filters("Armour/Evasion/Energy Shield"),
        Some(json!({ "ar": { "min": 1 }, "ev": { "min": 1 }, "es": { "min": 1 } }))
    );
}

#[test]
fn unknown_word_ward_gives_none() {
    assert_eq!(defence_filters("Energy Shield/Ward"), None);
}
