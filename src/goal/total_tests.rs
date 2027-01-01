use super::*;

const RARITY: &str = "#% increased Rarity of Items found";

fn lines(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

fn worn(slot: &str, explicit: &str) -> GearSlot {
    GearSlot {
        slot: slot.to_owned(),
        item: Some(SlotItem {
            explicits: lines(&[explicit]),
            ..SlotItem::for_test(slot)
        }),
        locked: false,
    }
}

#[test]
fn r1_rarity_16_on_the_base_and_27_on_a_mod_is_43() {
    let ring = lines(&[
        "16% increased Rarity of Items found",
        "+30% to Fire Resistance",
        "27% increased Rarity of Items found",
    ]);

    assert_eq!(line_total(&ring, RARITY), 43.0);
}

#[test]
fn a_reduced_line_is_another_mod() {
    assert_eq!(
        line_total(&lines(&["10% reduced Rarity of Items found"]), RARITY),
        0.0
    );
}

#[test]
fn a_minus_line_lowers_the_total_and_decimals_count() {
    let chaos = lines(&["+12.5% to Chaos Resistance", "-7% to Chaos Resistance"]);

    assert_eq!(line_total(&chaos, "#% to Chaos Resistance"), 5.5);
}

#[test]
fn r1_rarity_16_on_kept_boots_counts_and_12_on_changed_gloves_does_not() {
    let gear = [
        worn("Boots", "16% increased Rarity of Items found"),
        worn("Gloves", "12% increased Rarity of Items found"),
    ];

    assert_eq!(worn_total(&gear, &lines(&["Gloves"]), RARITY), 16.0);
}

#[test]
fn r1_a_jewel_a_flask_and_a_swap_weapon_do_not_count() {
    let gear = ["Jewel 32763", "Flask 1", "Weapon 1 Swap", "Charm 1"]
        .map(|slot| worn(slot, "16% increased Rarity of Items found"));

    assert_eq!(worn_total(&gear, &[], RARITY), 0.0);
}

#[test]
fn r2_12_all_resistances_and_30_fire_is_42_fire_12_cold_12_lightning() {
    let ring = lines(&[
        "+12% to all Elemental Resistances",
        "+30% to Fire Resistance",
    ]);

    assert_eq!(resist_totals(ring.iter()), [42.0, 12.0, 12.0]);
}

#[test]
fn r2_25_fire_and_cold_resistances_counts_for_both() {
    let ring = lines(&["+25% to Fire and Cold Resistances"]);

    assert_eq!(resist_totals(ring.iter()), [25.0, 25.0, 0.0]);
}

#[test]
fn r2_maximum_fire_resistance_is_not_fire_resistance() {
    let boots = lines(&["+2% to Maximum Fire Resistance"]);

    assert_eq!(resist_totals(boots.iter()), [0.0, 0.0, 0.0]);
}
