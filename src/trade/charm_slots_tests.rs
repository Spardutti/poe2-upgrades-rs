use super::*;
use crate::trade::test_listing::listing;

fn listed_with(slots: &str) -> Listing {
    Listing {
        implicits: vec![slots.to_owned()],
        ..listing("a")
    }
}

#[test]
fn a_worn_belt_with_2_slots_and_a_plus_1_rune_opens_3() {
    let belt = SlotItem {
        implicits: vec![
            "17% increased Charm Effect Duration".to_owned(),
            "Has 2 Charm Slots".to_owned(),
        ],
        runes: vec!["+1 Charm Slot".to_owned()],
        ..SlotItem::for_test("Morbid Clasp")
    };

    assert_eq!(item_charm_slots(&belt), 3);
}

#[test]
fn a_belt_with_1_slot_against_your_2_is_a_change() {
    assert_eq!(
        charm_slot_change(&listed_with("Has 1 Charm Slot"), 2),
        Some(CharmSlotChange {
            listing: 1,
            yours: 2
        })
    );
}

#[test]
fn a_belt_with_3_slots_against_your_2_is_a_change() {
    assert_eq!(
        charm_slot_change(&listed_with("Has 3 Charm Slots"), 2),
        Some(CharmSlotChange {
            listing: 3,
            yours: 2
        })
    );
}

#[test]
fn a_belt_with_2_slots_against_your_2_is_no_change() {
    assert_eq!(
        charm_slot_change(&listed_with("Has 2 Charm Slots"), 2),
        None
    );
}
