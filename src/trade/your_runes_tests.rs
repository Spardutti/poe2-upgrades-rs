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
fn r4_gloves_with_can_roll_marksman_modifiers_keep_their_own_runes_when_yours_give_18_cold_res() {
    let marksman = "Can roll Marksman modifiers".to_owned();
    let worn = SlotItem {
        item_type: "Gloves".to_owned(),
        runes: vec!["+18% to Cold Resistance".to_owned()],
        sockets: 1,
        ..SlotItem::for_test("Rapture Touch")
    };
    let mut listings = [Listing {
        runes: vec![marksman.clone()],
        ..staff_with(1)
    }];

    count_your_runes(&mut listings, Some(&worn), "Gloves");

    assert_eq!(*listings[0].counted_runes(), [marksman]);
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
fn the_same_runes_in_another_order_are_not_marked() {
    let both = [YOURS.to_owned(), ITS_OWN.to_owned()];
    let mut worn = worn_staff();
    worn.runes = both.to_vec();
    let mut listings = [staff_with(2)];
    listings[0].runes = both.into_iter().rev().collect();

    count_your_runes(&mut listings, Some(&worn), "Staff");

    assert_eq!(listings[0].your_runes, None);
}

#[test]
fn a_bonded_line_the_site_wraps_differently_does_not_mark_the_same_rune() {
    let mut worn = worn_staff();
    worn.runes
        .extend(["Bonded: gain an".to_owned(), "Bonded: Infusion".to_owned()]);
    let mut listings = [staff_with(2)];
    listings[0].runes = vec![YOURS.to_owned(), "Bonded: gain an\nInfusion".to_owned()];

    count_your_runes(&mut listings, Some(&worn), "Staff");

    assert_eq!(listings[0].your_runes, None);
}

#[test]
fn a_worn_staff_that_raises_its_runes_does_not_lend_them() {
    let mut worn = worn_staff();
    worn.explicits = vec!["60% increased effect of Socketed Augment Items".to_owned()];

    assert_eq!(counted(2, Some(&worn), "Staff"), [ITS_OWN]);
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

#[test]
fn r4_gloves_with_18_cold_res_runes_keep_them_when_yours_can_roll_marksman_modifiers() {
    let cold = "+18% to Cold Resistance".to_owned();
    let worn = SlotItem {
        item_type: "Gloves".to_owned(),
        runes: vec!["Can roll Marksman modifiers".to_owned()],
        sockets: 1,
        ..SlotItem::for_test("Bramble Nails")
    };
    let mut listings = [Listing {
        runes: vec![cold.clone()],
        ..staff_with(1)
    }];

    count_your_runes(&mut listings, Some(&worn), "Gloves");

    assert_eq!(*listings[0].counted_runes(), [cold]);
}
