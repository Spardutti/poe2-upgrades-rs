use super::*;
use crate::gear::test_gear::{item, stats};
use crate::pob::SlotTrial;

fn boots_trial(after_ehp: f64) -> ItemTrial {
    ItemTrial {
        fits: Vec::new(),
        before: stats(5000.0),
        slots: vec![SlotTrial {
            slot: "Boots".to_owned(),
            replacing: None,
            stats: stats(after_ehp),
        }],
    }
}

fn pair(slot: &str, target: Option<&str>, placement: Placement) -> SlotPair {
    SlotPair {
        slot: slot.to_owned(),
        target_slot: slot.to_owned(),
        yours: None,
        target: target.map(item),
        placement,
    }
}

#[test]
fn a_trial_from_ehp_5000_to_5600_in_boots_is_a_gain_of_12_ehp() {
    let gap = gap_from_trial(Ok(boots_trial(5600.0)), "Boots");

    let Gap::Gain { gain } = gap else {
        panic!("expected a gain, got {gap:?}");
    };
    assert_eq!((gain.ehp_pct, gain.dps_pct), (12.0, 0.0));
}

#[test]
fn a_trial_without_your_slot_cannot_score() {
    let gap = gap_from_trial(Ok(boots_trial(5600.0)), "Gloves");

    let expected = Gap::CantScore {
        message: "the target's item does not fit your Gloves".to_owned(),
    };
    assert_eq!(gap, expected);
}

#[test]
fn a_target_with_empty_weapon_2_is_nothing_there() {
    let gap = gap_without_pob(&pair("Weapon 2", None, Placement::Scored));

    assert_eq!(gap, Some(Gap::NothingThere));
}

#[test]
fn a_swap_pair_is_unplaced_swap_only() {
    let gap = gap_without_pob(&pair(
        "Weapon 1 Swap",
        Some("Chaos Stem"),
        Placement::SwapOnly,
    ));

    let expected = Gap::Unplaced {
        placement: Placement::SwapOnly,
    };
    assert_eq!(gap, Some(expected));
}

#[test]
fn a_scored_pair_with_a_target_item_needs_pob() {
    assert_eq!(
        gap_without_pob(&pair("Boots", Some("Beast Slippers"), Placement::Scored)),
        None
    );
}
