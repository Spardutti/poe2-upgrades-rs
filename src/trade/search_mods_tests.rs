use super::*;
use crate::pob::Rarity;
use serde_json::json;

const WORDS: [&str; 15] = [
    "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet",
    "Kilo", "Lima", "Mike", "November", "Oscar",
];

fn stats() -> StatIndex {
    let mut entries = vec![
        json!({ "id": "fire", "text": "#% to Fire Resistance" }),
        json!({ "id": "cold", "text": "#% to Cold Resistance" }),
        json!({ "id": "life", "text": "# to maximum Life" }),
        json!({ "id": "mana", "text": "# to maximum Mana" }),
        json!({ "id": "levels", "text": "# to Level of all Spell Skills" }),
    ];
    entries.extend(WORDS.map(|word| json!({ "id": word, "text": format!("# to {word}") })));
    let implicit = [json!({ "id": "implicit.cold", "text": "#% to Cold Resistance" })];
    let json = json!({ "result": [
        { "id": "explicit", "entries": entries },
        { "id": "implicit", "entries": implicit }
    ] });
    StatIndex::from_json(&json.to_string()).unwrap()
}

fn ring(explicits: &[&str]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 0,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

fn weights(pairs: &[(&str, f64)]) -> ModWeights {
    let map: serde_json::Map<String, serde_json::Value> = pairs
        .iter()
        .map(|(line, worth)| ((*line).to_owned(), json!(worth)))
        .collect();
    serde_json::from_value(serde_json::Value::Object(map)).unwrap()
}

fn lines(target: &SlotItem, weights: &ModWeights) -> Vec<String> {
    search_mods(target, &stats(), weights)
        .mods
        .into_iter()
        .map(|m| m.line)
        .collect()
}

const FIRE_AND_LIFE: [&str; 2] = ["+30% to Fire Resistance", "+40 to maximum Life"];

#[test]
fn empty_weights_keep_the_target_fire_res_and_life_and_add_nothing() {
    assert_eq!(
        lines(&ring(&FIRE_AND_LIFE), &ModWeights::default()),
        FIRE_AND_LIFE
    );
}

#[test]
fn life_worth_0_on_a_ci_build_is_dropped_and_fire_res_stays() {
    let weights = weights(&[
        ("+30% to Fire Resistance", 0.1),
        ("+40 to maximum Life", 0.0),
    ]);

    assert_eq!(
        lines(&ring(&FIRE_AND_LIFE), &weights),
        ["+30% to Fire Resistance"]
    );
}

#[test]
fn plus_3_spell_levels_with_a_known_worth_are_wanted_but_not_required() {
    let target = ring(&["+3 to Level of all Spell Skills"]);
    let weights = weights(&[("+3 to Level of all Spell Skills", 16.0)]);

    let mods = search_mods(&target, &stats(), &weights).mods;

    assert_eq!((mods.len(), mods[0].required), (1, false));
}

#[test]
fn cold_res_worth_6_then_own_fire_res_worth_3_then_mana_worth_2() {
    let weights = weights(&[
        ("+30% to Fire Resistance", 0.1),
        ("+100 to maximum Mana", 0.02),
        ("+40% to Cold Resistance", 0.15),
    ]);

    assert_eq!(
        lines(&ring(&["+30% to Fire Resistance"]), &weights),
        [
            "+40% to Cold Resistance",
            "+30% to Fire Resistance",
            "+100 to maximum Mana"
        ]
    );
}

#[test]
fn own_life_and_rollable_life_search_once_as_the_139_top_roll() {
    let weights = weights(&[("+40 to maximum Life", 0.5), ("+139 to maximum Life", 0.5)]);

    assert_eq!(
        lines(&ring(&["+40 to maximum Life"]), &weights),
        ["+139 to maximum Life"]
    );
}

#[test]
fn rollable_line_worth_0_is_left_out() {
    let weights = weights(&[("+40 to maximum Life", 0.5), ("+100 to maximum Mana", 0.0)]);

    assert_eq!(
        lines(&ring(&["+40 to maximum Life"]), &weights),
        ["+40 to maximum Life"]
    );
}

#[test]
fn two_rollable_lines_worth_the_same_go_in_line_order() {
    let weights = weights(&[("+10 to Bravo", 1.0), ("+10 to Alpha", 1.0)]);

    assert_eq!(
        lines(&ring(&[]), &weights),
        ["+10 to Alpha", "+10 to Bravo"]
    );
}

#[test]
fn three_target_mods_and_12_rollable_lines_give_exactly_10_mods() {
    let target = ring(&[
        "+30% to Fire Resistance",
        "+40 to maximum Life",
        "+50 to maximum Mana",
    ]);
    let mut pairs: Vec<(String, f64)> = target
        .explicits
        .iter()
        .map(|line| (line.clone(), 1.0))
        .collect();
    pairs.extend(
        WORDS[..12]
            .iter()
            .enumerate()
            .map(|(i, word)| (format!("+1 to {word}"), i as f64 + 1.0)),
    );
    let borrowed: Vec<(&str, f64)> = pairs
        .iter()
        .map(|(line, worth)| (line.as_str(), *worth))
        .collect();

    let found = lines(&target, &weights(&borrowed));

    assert_eq!(found.len(), MAX_SEARCH_MODS);
    assert_eq!(
        &found[..4],
        [
            "+50 to maximum Mana",
            "+40 to maximum Life",
            "+30% to Fire Resistance",
            "+1 to Lima"
        ]
    );
    assert_eq!(found[9], "+1 to Foxtrot");
}

#[test]
fn a_normal_ring_with_no_mods_searches_its_best_rollable_lines() {
    let weights = weights(&[
        ("+139 to maximum Life", 0.5),
        ("+45% to Fire Resistance", 0.1),
    ]);

    assert_eq!(
        lines(&ring(&[]), &weights),
        ["+139 to maximum Life", "+45% to Fire Resistance"]
    );
}

#[path = "search_mods_implicit_tests.rs"]
mod implicit;

#[path = "search_mods_rank_tests.rs"]
mod rank;
