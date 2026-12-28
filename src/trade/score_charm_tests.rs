use super::*;

fn belt_score(your_charm_slots: Option<u32>) -> Option<CharmSlotChange> {
    let mut score = score_of(Ok(trial("Belt", 1586.0)), "Belt", None);
    let belt = Listing {
        implicits: vec!["Has 1 Charm Slot".to_owned()],
        ..crate::trade::test_listing::listing("a")
    };
    mark_charm_slots(&mut score, &belt, your_charm_slots);
    let Score::Upgrade { charm_slots, .. } = score else {
        panic!("expected an upgrade");
    };
    charm_slots
}

#[test]
fn a_1_slot_belt_against_your_2_scores_the_change() {
    let expected = CharmSlotChange {
        listing: 1,
        yours: 2,
    };
    assert_eq!(belt_score(Some(2)), Some(expected));
}

#[test]
fn no_worn_belt_leaves_charm_slots_none() {
    assert_eq!(belt_score(None), None);
}
