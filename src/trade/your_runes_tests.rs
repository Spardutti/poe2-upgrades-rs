use super::*;
use crate::trade::item_text::listing_item_text;
use crate::trade::test_listing::listing;

const YOURS: &str = "+1 to Level of all Spell Skills";
const ITS_OWN: &str = "50% increased Spell Damage";

fn worn_staff() -> SlotItem {
    SlotItem {
        item_type: "Staff".to_owned(),
        runes: vec![YOURS.to_owned()],
        sockets: 2,
        ..SlotItem::for_test("Grim Goad")
    }
}

fn staff_with(sockets: usize) -> Listing {
    Listing {
        runes: vec![ITS_OWN.to_owned()],
        sockets,
        ..listing("a")
    }
}

fn counted(sockets: usize, worn: Option<&SlotItem>, searched_type: &str) -> Vec<String> {
    let mut listings = [staff_with(sockets)];
    count_your_runes(&mut listings, worn, searched_type);
    listings[0].counted_runes().clone()
}

#[test]
fn a_staff_with_as_many_sockets_as_yours_counts_your_runes() {
    assert_eq!(counted(2, Some(&worn_staff()), "Staff"), [YOURS]);
}

#[test]
fn a_staff_with_one_socket_fewer_than_yours_counts_its_own_runes() {
    assert_eq!(counted(1, Some(&worn_staff()), "Staff"), [ITS_OWN]);
}

#[test]
fn a_wand_search_counts_its_own_runes_when_you_wear_a_staff() {
    assert_eq!(counted(2, Some(&worn_staff()), "Wand"), [ITS_OWN]);
}

#[test]
fn an_empty_slot_counts_its_own_runes() {
    assert_eq!(counted(2, None, "Staff"), [ITS_OWN]);
}

#[test]
fn a_worn_staff_without_runes_counts_its_own_runes() {
    let runeless = SlotItem {
        runes: Vec::new(),
        ..worn_staff()
    };

    assert_eq!(counted(2, Some(&runeless), "Staff"), [ITS_OWN]);
}

#[test]
fn a_listing_that_already_has_your_runes_is_not_marked() {
    let mut listings = [Listing {
        runes: vec![YOURS.to_owned()],
        ..staff_with(2)
    }];

    count_your_runes(&mut listings, Some(&worn_staff()), "Staff");

    assert_eq!(listings[0].your_runes, None);
}

#[test]
fn path_of_building_gets_your_rune_and_the_listing_keeps_showing_its_own() {
    let mut listings = [staff_with(2)];

    count_your_runes(&mut listings, Some(&worn_staff()), "Staff");

    let text = listing_item_text(&listings[0]);
    assert!(
        text.ends_with(&format!("--------\n{YOURS} (rune)")),
        "{text}"
    );
    assert_eq!(listings[0].runes, [ITS_OWN]);
}
