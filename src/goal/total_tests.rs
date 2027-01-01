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
fn an_old_staff_with_increased_spell_damage_counts_as_more() {
    let staff = GearSlot {
        item: Some(SlotItem {
            item_type: "Staff".to_owned(),
            explicits: lines(&["80% increased Spell Damage"]),
            ..SlotItem::for_test("Old Staff")
        }),
        ..worn("Weapon 1", "")
    };

    assert_eq!(worn_total(&[staff], &[], "#% more Spell Damage"), 80.0);
}

#[test]
fn r3_rage_loss_of_1_second_counts_beside_3_seconds() {
    let lines = [
        "Inherent Rage loss starts 1 second later".to_owned(),
        "Inherent Rage loss starts 3 seconds later".to_owned(),
    ];

    let total = line_total(&lines, "Inherent Rage loss starts # seconds later");

    assert_eq!(total, 4.0);
}
