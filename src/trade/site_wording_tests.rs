use crate::pob::SlotItem;
use crate::trade::ModWeights;
use crate::trade::StatIndex;
use crate::trade::avoid::avoid_group;
use crate::trade::stat_groups::{must_have_groups, sum_group, weight_group};
use crate::trade::stat_index::ModKind;
use crate::trade::target_mods::read_target_mods;
use serde_json::json;

fn stats() -> StatIndex {
    StatIndex::from_json(
        r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.dodge","text":"# metre to Dodge Roll distance"},
            {"id":"explicit.rage","text":"Inherent Rage loss starts 1 second later"},
            {"id":"explicit.leech","text":"Leech Life #% faster"},
            {"id":"explicit.slow","text":"#% increased Slowing Potency of Debuffs on You"}]}]}"##,
    )
    .unwrap()
}

fn ids(line: &str) -> Vec<String> {
    let index = stats();
    index.find(ModKind::Explicit, line).unwrap().to_vec()
}

#[test]
fn r2_0_5_metres_to_dodge_roll_finds_the_sites_metre_id() {
    assert_eq!(
        ids("+0.5 metres to Dodge Roll distance"),
        ["explicit.dodge"]
    );
}

#[test]
fn r2_rage_loss_5_seconds_later_finds_the_sites_1_second_later_id() {
    assert_eq!(
        ids("Inherent Rage loss starts 5 seconds later"),
        ["explicit.rage"]
    );
}

#[test]
fn r3_a_20_reduced_slowing_potency_item_weighs_minus_one_twentieth() {
    let boots = SlotItem {
        explicits: vec!["20% reduced Slowing Potency of Debuffs on You".to_owned()],
        ..SlotItem::for_test("Wrath Stride")
    };

    let group = weight_group(&read_target_mods(&boots, &stats()), &ModWeights::default());

    assert_eq!(
        group["filters"],
        json!([{ "id": "explicit.slow", "value": { "weight": -0.05 } }])
    );
}

#[test]
fn r3_a_goal_of_30_reduced_slowing_potency_sums_the_site_value_times_minus_1() {
    let line = "#% reduced Slowing Potency of Debuffs on You";

    let group = sum_group(line, 30.0, &stats()).unwrap();

    assert_eq!(
        group,
        json!({
            "type": "weight",
            "value": { "min": 30.0 },
            "filters": [{ "id": "explicit.slow", "value": { "weight": -1.0 } }]
        })
    );
}

#[test]
fn r3_a_goal_of_3_seconds_of_rage_loss_sums_the_sites_milliseconds_in_thousandths() {
    let group = sum_group("Inherent Rage loss starts # seconds later", 3.0, &stats()).unwrap();

    assert_eq!(group["filters"][0]["value"]["weight"], 0.001);
}

#[test]
fn r3_must_have_slower_leech_leaves_out_faster_leech() {
    let picked = ["Leech Life #% slower".to_owned()];

    let (groups, _) = must_have_groups(&picked, &stats());

    assert_eq!(
        groups[0]["filters"],
        json!([{ "id": "explicit.leech", "value": { "max": 0 } }])
    );
}

#[test]
fn r3_must_have_faster_leech_leaves_out_slower_leech() {
    let picked = ["Leech Life #% faster".to_owned()];

    let (groups, _) = must_have_groups(&picked, &stats());

    assert_eq!(
        groups[0]["filters"],
        json!([{ "id": "explicit.leech", "value": { "min": 0 } }])
    );
}

#[test]
fn r3_avoiding_slower_leech_keeps_faster_leech() {
    let (group, _) = avoid_group(&["Leech Life #% slower".to_owned()], &stats());

    assert_eq!(
        group.unwrap()["filters"],
        json!([{ "id": "explicit.leech", "value": { "max": 0 } }])
    );
}

#[test]
fn r2_rage_loss_1_second_later_finds_the_same_id_as_5_seconds() {
    assert_eq!(
        ids("Inherent Rage loss starts 1 second later"),
        ["explicit.rage"]
    );
}
