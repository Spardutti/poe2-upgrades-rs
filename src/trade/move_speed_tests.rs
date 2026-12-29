use super::*;
use crate::pob::Rarity;
use crate::trade::test_listing::listing;

fn boots(explicits: &[&str]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Storm Track".to_owned(),
        base: "Lizardscale Boots".to_owned(),
        base_level: 0,
        item_type: "Boots".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

fn listed_at(speed: f64) -> Listing {
    Listing {
        explicits: vec![format!("{speed}% increased Movement Speed")],
        ..listing("a")
    }
}

#[test]
fn boots_with_25_increased_movement_speed_read_25() {
    let item = boots(&["25% increased Movement Speed", "+40 to maximum Life"]);

    assert_eq!(item_move_speed(&item), 25.0);
}

#[test]
fn boots_with_25_explicit_and_a_5_rune_read_30() {
    let item = SlotItem {
        runes: vec!["5% increased Movement Speed".to_owned()],
        ..boots(&["25% increased Movement Speed"])
    };

    assert_eq!(item_move_speed(&item), 30.0);
}

#[test]
fn boots_without_a_speed_line_read_0() {
    assert_eq!(item_move_speed(&boots(&["+40 to maximum Life"])), 0.0);
}

#[test]
fn listing_with_10_explicit_and_5_rune_speed_reads_15() {
    let listed = Listing {
        runes: vec!["5% increased Movement Speed".to_owned()],
        ..listed_at(10.0)
    };

    assert_eq!(listing_move_speed(&listed), 15.0);
}

#[test]
fn listing_at_20_against_your_25_is_a_drop_of_20_and_25() {
    assert_eq!(
        speed_drop(&listed_at(20.0), 25.0),
        Some(SpeedDrop {
            listing: 20.0,
            yours: 25.0
        })
    );
}

#[test]
fn listing_at_25_against_your_25_is_no_drop() {
    assert_eq!(speed_drop(&listed_at(25.0), 25.0), None);
}

#[test]
fn speed_group_for_25_asks_for_the_total_speed_at_min_25() {
    assert_eq!(
        speed_group(25.0),
        json!({
            "type": "and",
            "filters": [{ "id": "pseudo.pseudo_increased_movement_speed", "value": { "min": 25.0 } }]
        })
    );
}

#[test]
fn boots_at_35_with_a_5_speed_rune_ask_a_listing_for_30() {
    let worn = SlotItem {
        runes: vec!["5% increased Movement Speed".to_owned()],
        ..SlotItem::for_test("Doom Stride")
    };

    assert_eq!(speed_beyond_your_runes(35.0, &worn), 30.0);
}
