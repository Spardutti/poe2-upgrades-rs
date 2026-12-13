use super::*;
use crate::pob::Rarity;
use crate::trade::test_listing::listing;

const SPEED: &str = "explicit.stat_2250533757";

fn boots(explicits: &[&str]) -> SlotItem {
    SlotItem {
        rarity: Rarity::Rare,
        name: "Storm Track".to_owned(),
        base: "Lizardscale Boots".to_owned(),
        base_level: 0,
        item_type: "Boots".to_owned(),
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
    }
}

fn listed_at(speed: f64) -> Listing {
    Listing {
        explicits: vec![speed_line(speed)],
        ..listing("a")
    }
}

fn stats(entries: &str) -> StatIndex {
    let json = format!(r#"{{"result":[{{"id":"explicit","entries":[{entries}]}}]}}"#);
    StatIndex::from_json(&json).unwrap()
}

#[test]
fn boots_with_25_increased_movement_speed_read_25() {
    let item = boots(&["25% increased Movement Speed", "+40 to maximum Life"]);

    assert_eq!(item_move_speed(&item), 25.0);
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
fn speed_group_for_25_asks_for_the_speed_id_at_min_25() {
    let index = stats(&format!(
        r##"{{"id":"{SPEED}","text":"#% increased Movement Speed"}}"##
    ));

    assert_eq!(
        speed_group(&index, 25.0),
        Some(json!({
            "type": "count",
            "value": { "min": 1 },
            "filters": [{ "id": SPEED, "value": { "min": 25.0 } }]
        }))
    );
}

#[test]
fn speed_group_without_the_stat_on_the_site_is_none() {
    let index = stats(r##"{"id":"explicit.stat_1","text":"# to maximum Life"}"##);

    assert_eq!(speed_group(&index, 25.0), None);
}
