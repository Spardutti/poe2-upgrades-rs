use super::*;
use crate::pob::SlotItem;
use crate::trade::ModWeights;

const FIRE: &str = "explicit.stat_3372524247";
const LIFE: &str = "explicit.stat_3299347043";
const LIGHTNING: &str = "explicit.stat_1671376347";
const SPIRIT_A: &str = "explicit.stat_3981240776";
const SPIRIT_B: &str = "explicit.stat_2704225257";
const SPELL_LEVELS: &str = "explicit.stat_124131830";

fn stats() -> StatIndex {
    let json = format!(
        r##"{{"result":[{{"id":"explicit","entries":[
            {{"id":"{FIRE}","text":"#% to Fire Resistance"}},
            {{"id":"{LIFE}","text":"# to maximum Life"}},
            {{"id":"{LIGHTNING}","text":"#% to Lightning Resistance"}},
            {{"id":"{SPIRIT_A}","text":"# to Spirit"}},
            {{"id":"{SPIRIT_B}","text":"# to Spirit"}},
            {{"id":"{SPELL_LEVELS}","text":"# to Level of all Spell Skills"}}]}}]}}"##
    );
    StatIndex::from_json(&json).unwrap()
}

fn ring(explicits: &[&str]) -> SlotItem {
    SlotItem {
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 0,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

fn request(target: SlotItem) -> SearchRequest {
    SearchRequest {
        league: "Standard".to_owned(),
        target,
        budget: None,
        sellers: Sellers::All,
        max_level: None,
        min_move_speed: None,
        base: BaseMode::Any,
        weights: ModWeights::default(),
        must_have: Vec::new(),
        avoid: Vec::new(),
        min_spirit: None,
    }
}

fn body(target: SlotItem, sort: Sort) -> Value {
    build_query(&request(target), &stats(), sort).unwrap().body
}

#[path = "query_error_tests.rs"]
mod errors;

#[path = "query_must_have_tests.rs"]
mod must_have;

#[path = "query_avoid_tests.rs"]
mod avoid;

#[path = "query_sellers_tests.rs"]
mod sellers;

#[path = "query_level_tests.rs"]
mod level;

#[path = "query_speed_tests.rs"]
mod speed;

#[path = "query_base_tests.rs"]
mod base;

#[path = "query_weights_tests.rs"]
mod weights;

#[path = "query_budget_tests.rs"]
mod budget;

const FIRE_AND_LIFE: [&str; 2] = ["+30% to Fire Resistance", "+40 to maximum Life"];

#[test]
fn fire_res_30_and_life_40_by_likeness_weigh_1_30th_and_1_40th_sorted_by_statgroup() {
    let body = body(ring(&FIRE_AND_LIFE), Sort::Likeness);

    let expected_group = json!({
        "type": "weight",
        "filters": [
            { "id": FIRE, "value": { "weight": 1.0 / 30.0 } },
            { "id": LIFE, "value": { "weight": 1.0 / 40.0 } }
        ]
    });
    assert_eq!(
        (&body["query"]["stats"][0], &body["sort"]),
        (&expected_group, &json!({ "statgroup.0": "desc" }))
    );
}

#[test]
fn spell_levels_add_a_must_have_group_after_the_main_group() {
    let body = body(
        ring(&["+40 to maximum Life", "+3 to Level of all Spell Skills"]),
        Sort::Price,
    );

    assert_eq!(
        body["query"]["stats"][1],
        json!({ "type": "count", "value": { "min": 1 }, "filters": [{ "id": SPELL_LEVELS }] })
    );
}

#[test]
fn rare_ring_with_3_mods_by_price_is_a_count_of_2_sorted_by_price_asc() {
    let mods = [
        FIRE_AND_LIFE[0],
        FIRE_AND_LIFE[1],
        "+20% to Lightning Resistance",
    ];

    let body = body(ring(&mods), Sort::Price);

    let group = &body["query"]["stats"][0];
    assert_eq!(
        (&group["type"], &group["value"]["min"], &body["sort"]),
        (&json!("count"), &json!(2), &json!({ "price": "asc" }))
    );
}

#[test]
fn rare_ring_with_1_mod_by_price_is_a_count_of_1() {
    let body = body(ring(&["+30% to Fire Resistance"]), Sort::Price);

    assert_eq!(body["query"]["stats"][0]["value"]["min"], json!(1));
}

#[test]
fn bonded_mod_without_trade_id_lands_in_skipped() {
    let target = ring(&["+30% to Fire Resistance", "Bonded: +5 to Spirit"]);

    let query = build_query(&request(target), &stats(), Sort::Likeness).unwrap();

    assert_eq!(query.skipped, ["Bonded: +5 to Spirit"]);
}

#[test]
fn unique_apocalypse_twirl_searches_by_name_and_base_sorted_by_price() {
    let target = SlotItem {
        rarity: Rarity::Unique,
        name: "Apocalypse Twirl".to_owned(),
        ..ring(&FIRE_AND_LIFE)
    };

    let body = body(target, Sort::Likeness);

    let query = &body["query"];
    assert_eq!(
        (
            &query["name"],
            &query["type"],
            &query["stats"],
            &body["sort"]
        ),
        (
            &json!("Apocalypse Twirl"),
            &json!("Sapphire Ring"),
            &Value::Null,
            &json!({ "price": "asc" })
        )
    );
}

#[test]
fn ring_category_is_accessory_ring() {
    let body = body(ring(&FIRE_AND_LIFE), Sort::Price);

    assert_eq!(
        body["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
        json!("accessory.ring")
    );
}

#[test]
fn one_spirit_line_with_two_ids_searches_both_and_counts_as_1_mod() {
    let body = body(ring(&["+30 to Spirit"]), Sort::Price);

    let group = &body["query"]["stats"][0];
    assert_eq!(
        (&group["filters"], &group["value"]["min"]),
        (&json!([{ "id": SPIRIT_A }, { "id": SPIRIT_B }]), &json!(1))
    );
}
