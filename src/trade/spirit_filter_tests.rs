use super::*;
use crate::pob::Rarity;
use serde_json::json;

const SPIRIT_A: &str = "explicit.stat_3981240776";
const SPIRIT_B: &str = "explicit.stat_2704225257";

fn armour(explicits: &[&str]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Doom Shell".to_owned(),
        base: "Garment".to_owned(),
        base_level: 0,
        item_type: "Body Armour".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

fn stats(entries: &str) -> StatIndex {
    let json = format!(r##"{{"result":[{{"id":"explicit","entries":[{entries}]}}]}}"##);
    StatIndex::from_json(&json).unwrap()
}

#[test]
fn item_with_spirit_30_explicit_and_rune_10_has_30() {
    let item = SlotItem {
        runes: vec!["+10 to Spirit".to_owned()],
        ..armour(&["+30 to Spirit", "+40 to maximum Life"])
    };

    assert_eq!(item_spirit(&item), 30.0);
}

#[test]
fn item_without_spirit_lines_has_0() {
    assert_eq!(item_spirit(&armour(&["+40 to maximum Life"])), 0.0);
}

#[test]
fn wearing_30_spirit_and_needing_25_asks_for_55() {
    let yours = armour(&["+30 to Spirit"]);

    assert_eq!(min_item_spirit(Some(&yours), 25.0), 55.0);
}

#[test]
fn empty_slot_needing_25_asks_for_25() {
    assert_eq!(min_item_spirit(None, 25.0), 25.0);
}

#[test]
fn spirit_group_min_55_weighs_both_spirit_ids_1() {
    let index = stats(&format!(
        r##"{{"id":"{SPIRIT_A}","text":"# to Spirit"}},{{"id":"{SPIRIT_B}","text":"# to Spirit"}}"##
    ));

    assert_eq!(
        spirit_group(55.0, &index),
        Some(json!({
            "type": "weight",
            "value": { "min": 55.0 },
            "filters": [
                { "id": SPIRIT_A, "value": { "weight": 1.0 } },
                { "id": SPIRIT_B, "value": { "weight": 1.0 } }
            ]
        }))
    );
}

#[test]
fn spirit_group_is_none_when_the_site_has_no_spirit_id() {
    let index = stats(r##"{"id":"explicit.stat_3299347043","text":"# to maximum Life"}"##);

    assert_eq!(spirit_group(55.0, &index), None);
}

#[test]
fn spirit_group_also_sums_the_implicit_spirit_id() {
    let json = format!(
        r##"{{"result":[{{"id":"explicit","entries":[{{"id":"{SPIRIT_A}","text":"# to Spirit"}}]}},
            {{"id":"implicit","entries":[{{"id":"implicit.stat_3981240776","text":"# to Spirit"}}]}}]}}"##
    );
    let index = StatIndex::from_json(&json).unwrap();

    let group = spirit_group(55.0, &index).unwrap();

    let ids: Vec<&str> = group["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|filter| filter["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [SPIRIT_A, "implicit.stat_3981240776"]);
}

#[test]
fn r3_a_61_spirit_robe_with_6_free_must_keep_55() {
    assert_eq!(
        spirit_to_keep(Some(&armour(&["+61 to Spirit"])), 6.0),
        Some(55.0)
    );
}

#[test]
fn r3_a_61_spirit_robe_with_10_short_must_keep_61() {
    assert_eq!(
        spirit_to_keep(Some(&armour(&["+61 to Spirit"])), -10.0),
        Some(61.0)
    );
}

#[test]
fn r3_a_30_spirit_robe_with_30_free_must_keep_none() {
    assert_eq!(
        spirit_to_keep(Some(&armour(&["+30 to Spirit"])), 30.0),
        None
    );
}

#[test]
fn r3_an_empty_slot_must_keep_none() {
    assert_eq!(spirit_to_keep(None, 0.0), None);
}

#[test]
fn r3_spirit_from_a_rune_is_left_out_because_the_site_filter_cannot_see_it() {
    let robe = SlotItem {
        runes: vec!["+50 to Spirit".to_owned()],
        ..armour(&["+61 to Spirit"])
    };

    assert_eq!(spirit_to_keep(Some(&robe), 0.0), Some(61.0));
}

#[test]
fn r3_typing_10_on_a_61_spirit_robe_with_a_50_spirit_rune_asks_for_71() {
    let robe = SlotItem {
        runes: vec!["+50 to Spirit".to_owned()],
        ..armour(&["+61 to Spirit"])
    };

    assert_eq!(min_item_spirit(Some(&robe), 10.0), 71.0);
}
