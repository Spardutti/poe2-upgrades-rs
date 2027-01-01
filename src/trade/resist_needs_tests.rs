use super::*;
use crate::pob::Attributes;

fn missing(fire: f64, cold: f64, lightning: f64) -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 500.0,
        energy_shield: 0.0,
        fire_res: 75.0 - fire,
        cold_res: 75.0 - cold,
        lightning_res: 75.0 - lightning,
        chaos_res: 0.0,
        total_ehp: 600.0,
        spirit: 0.0,
        spirit_unreserved: 0.0,
        missing_fire_res: fire,
        missing_cold_res: cold,
        missing_lightning_res: lightning,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        uncapped_res: [0.0; 3],
        attributes: Attributes::default(),
    }
}

#[test]
fn capped_build_missing_23_fire_and_7_cold_without_the_item_needs_just_those() {
    let needs = resist_needs(&missing(0.0, 0.0, 0.0), &missing(23.0, 7.0, 0.0));

    assert_eq!(
        needs.group(),
        Some(json!({ "type": "and", "filters": [
            { "id": "pseudo.pseudo_total_fire_resistance", "value": { "min": 23.0 } },
            { "id": "pseudo.pseudo_total_cold_resistance", "value": { "min": 7.0 } },
        ] }))
    );
}

#[test]
fn capped_build_settles_every_element_and_the_all_resistances_line() {
    let needs = resist_needs(&missing(0.0, 0.0, 0.0), &missing(23.0, 7.0, 0.0));

    assert_eq!(
        needs.settled(),
        [
            "#% to Fire Resistance",
            "#% to Cold Resistance",
            "#% to Lightning Resistance",
            "#% to Fire and Cold Resistances",
            "#% to Fire and Lightning Resistances",
            "#% to Cold and Lightning Resistances",
            "#% to all Elemental Resistances",
        ]
    );
}

#[test]
fn fire_1_below_cap_is_neither_needed_nor_settled() {
    let needs = resist_needs(&missing(1.0, 0.0, 0.0), &missing(30.0, 7.0, 0.0));

    assert_eq!(
        (needs.group(), needs.settled()),
        (
            Some(json!({ "type": "and", "filters": [
                { "id": "pseudo.pseudo_total_cold_resistance", "value": { "min": 7.0 } },
            ] })),
            vec![
                "#% to Cold Resistance".to_owned(),
                "#% to Lightning Resistance".to_owned(),
                "#% to Cold and Lightning Resistances".to_owned(),
            ]
        )
    );
}

#[test]
fn item_that_adds_no_needed_resistance_asks_for_no_group() {
    let needs = resist_needs(&missing(0.0, 0.0, 0.0), &missing(0.0, 0.0, 0.0));

    assert_eq!(needs.group(), None);
}

#[test]
fn your_20_fire_and_5_all_res_runes_lower_a_40_fire_and_7_cold_need_to_15_and_2() {
    let mut worn = SlotItem::for_test("Soul Salvation");
    worn.runes = vec![
        "+20% to Fire Resistance".to_owned(),
        "+5% to all Elemental Resistances".to_owned(),
    ];

    let needs = ResistNeeds::for_test(Some(40.0), Some(7.0), None).beyond_your_runes(&worn);

    assert_eq!(needs, ResistNeeds::for_test(Some(15.0), Some(2.0), None));
}

#[test]
fn a_20_fire_rune_over_a_need_of_12_asks_for_no_group_and_stays_settled() {
    let mut worn = SlotItem::for_test("Soul Salvation");
    worn.runes = vec!["+20% to Fire Resistance".to_owned()];

    let needs = ResistNeeds::for_test(Some(12.0), None, None).beyond_your_runes(&worn);

    assert_eq!(
        (needs.group(), needs.settled()),
        (None, vec!["#% to Fire Resistance".to_owned()])
    );
}
