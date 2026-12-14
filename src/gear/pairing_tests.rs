use super::*;
use crate::gear::test_gear::{item, slot};

fn read(pairs: &[SlotPair]) -> Vec<(&str, &str, Placement)> {
    pairs
        .iter()
        .map(|p| (p.slot.as_str(), p.target_slot.as_str(), p.placement))
        .collect()
}

#[test]
fn helmet_pairs_with_the_targets_helmet_as_scored() {
    let pairs = pair_gear(
        vec![slot("Helmet", Some("Victory Crest"))],
        vec![slot("Helmet", Some("Dragon Salvation"))],
    );

    assert_eq!(read(&pairs), [("Helmet", "Helmet", Placement::Scored)]);
    assert_eq!(
        (pairs[0].yours.clone(), pairs[0].target.clone()),
        (Some(item("Victory Crest")), Some(item("Dragon Salvation")))
    );
}

#[test]
fn your_jewel_26725_pairs_with_the_targets_first_jewel_61834() {
    let pairs = pair_gear(
        vec![slot("Jewel 26725", None)],
        vec![slot("Jewel 61834", Some("Rune Gleam"))],
    );

    assert_eq!(
        read(&pairs),
        [("Jewel 26725", "Jewel 61834", Placement::Scored)]
    );
}

#[test]
fn an_empty_target_socket_is_skipped_when_pairing_jewels() {
    let pairs = pair_gear(
        vec![slot("Jewel 1", Some("Grim Spark"))],
        vec![slot("Jewel 5", None), slot("Jewel 9", Some("Rune Gleam"))],
    );

    assert_eq!(read(&pairs), [("Jewel 1", "Jewel 9", Placement::Scored)]);
}

#[test]
fn the_targets_third_jewel_with_two_sockets_of_yours_is_no_socket() {
    let pairs = pair_gear(
        vec![slot("Jewel 1", None), slot("Jewel 2", None)],
        vec![
            slot("Jewel 7", Some("A")),
            slot("Jewel 8", Some("B")),
            slot("Jewel 9", Some("Glimmer Knot")),
        ],
    );

    assert_eq!(
        read(&pairs)[2],
        ("Jewel 9 (target)", "Jewel 9", Placement::NoSocket)
    );
}

#[test]
fn your_second_socket_with_one_target_jewel_has_no_target() {
    let pairs = pair_gear(
        vec![slot("Jewel 1", None), slot("Jewel 2", None)],
        vec![slot("Jewel 7", Some("A"))],
    );

    assert_eq!(
        (pairs[1].slot.as_str(), pairs[1].target.is_none()),
        ("Jewel 2", true)
    );
}

#[test]
fn weapon_1_swap_is_swap_only() {
    let pairs = pair_gear(
        vec![slot("Weapon 1 Swap", Some("Bolt Song"))],
        vec![slot("Weapon 1 Swap", Some("Chaos Stem"))],
    );

    assert_eq!(pairs[0].placement, Placement::SwapOnly);
}

#[test]
fn a_locked_charm_3_is_locked() {
    let charm = GearSlot {
        locked: true,
        ..slot("Charm 3", None)
    };

    let pairs = pair_gear(vec![charm], vec![slot("Charm 3", Some("Iron Ward"))]);

    assert_eq!(pairs[0].placement, Placement::Locked);
}

#[test]
fn gear_comes_before_jewels_in_your_order() {
    let pairs = pair_gear(
        vec![
            slot("Jewel 1", None),
            slot("Weapon 1", None),
            slot("Boots", None),
        ],
        vec![slot("Boots", None), slot("Weapon 1", None)],
    );

    let slots: Vec<&str> = pairs.iter().map(|p| p.slot.as_str()).collect();
    assert_eq!(slots, ["Weapon 1", "Boots", "Jewel 1"]);
}

#[test]
fn a_leftover_target_jewel_never_shares_a_slot_name_with_your_socket() {
    let pairs = pair_gear(
        vec![slot("Jewel 200", None)],
        vec![slot("Jewel 100", Some("A")), slot("Jewel 200", Some("B"))],
    );

    let slots: Vec<&str> = pairs.iter().map(|p| p.slot.as_str()).collect();
    assert_eq!(slots, ["Jewel 200", "Jewel 200 (target)"]);
}
