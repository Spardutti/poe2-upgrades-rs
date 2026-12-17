use super::*;

fn avoiding(target: SlotItem, avoid: &[&str]) -> SearchRequest {
    SearchRequest {
        avoid: avoid.iter().map(|t| (*t).to_owned()).collect(),
        ..request(target)
    }
}

#[test]
fn avoided_lightning_res_adds_a_not_group_of_its_id_last() {
    let request = avoiding(ring(&FIRE_AND_LIFE), &["#% to Lightning Resistance"]);

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({ "type": "not", "filters": [{ "id": LIGHTNING }] });
    let groups = body["query"]["stats"].as_array().unwrap();
    assert_eq!((groups.len(), &groups[1]), (2, &expected));
}

#[test]
fn the_targets_avoided_fire_res_is_not_weighed() {
    let request = avoiding(ring(&FIRE_AND_LIFE), &["#% to Fire Resistance"]);

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({
        "type": "weight",
        "filters": [{ "id": LIFE, "value": { "weight": 1.0 / 40.0 } }]
    });
    assert_eq!(body["query"]["stats"][0], expected);
}

#[test]
fn an_avoided_rollable_lightning_res_is_not_added_to_the_weights() {
    let request = SearchRequest {
        weights: serde_json::from_str(
            r#"{"+30% to Fire Resistance":0.1,"+45% to Lightning Resistance":0.2}"#,
        )
        .unwrap(),
        ..avoiding(
            ring(&["+30% to Fire Resistance"]),
            &["#% to Lightning Resistance"],
        )
    };

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({
        "type": "weight",
        "filters": [{ "id": FIRE, "value": { "weight": 0.1 } }]
    });
    assert_eq!(body["query"]["stats"][0], expected);
}

#[test]
fn an_avoided_mod_the_site_does_not_list_comes_back_skipped() {
    let request = avoiding(ring(&FIRE_AND_LIFE), &["# to Nonsense"]);

    let query = build_query(&request, &stats(), Sort::Likeness).unwrap();

    assert_eq!(query.skipped, ["# to Nonsense"]);
}

#[test]
fn avoided_chaos_res_also_blocks_its_implicit_id() {
    let json = format!(
        r##"{{"result":[
            {{"id":"explicit","entries":[{{"id":"{FIRE}","text":"#% to Fire Resistance"}},{{"id":"explicit.chaos","text":"#% to Chaos Resistance"}}]}},
            {{"id":"implicit","entries":[{{"id":"implicit.chaos","text":"#% to Chaos Resistance"}}]}}]}}"##
    );
    let stats = StatIndex::from_json(&json).unwrap();
    let request = avoiding(
        ring(&["+30% to Fire Resistance"]),
        &["#% to Chaos Resistance"],
    );

    let body = build_query(&request, &stats, Sort::Likeness).unwrap().body;

    let expected = json!({ "type": "not", "filters": [{ "id": "explicit.chaos" }, { "id": "implicit.chaos" }] });
    assert_eq!(body["query"]["stats"][1], expected);
}
