use super::*;

#[test]
fn life_weighed_0_5_by_pob_weighs_0_5_and_unweighed_fire_res_keeps_1_30th() {
    let request = SearchRequest {
        weights: serde_json::from_str(r#"{"+40 to maximum Life":0.5}"#).unwrap(),
        ..request(ring(&FIRE_AND_LIFE))
    };

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected_group = json!({
        "type": "weight",
        "filters": [
            { "id": FIRE, "value": { "weight": 1.0 / 30.0 } },
            { "id": LIFE, "value": { "weight": 0.5 } }
        ]
    });
    assert_eq!(body["query"]["stats"][0], expected_group);
}

#[test]
fn a_price_search_counts_only_the_targets_fire_res_not_rollable_lightning() {
    let request = SearchRequest {
        weights: serde_json::from_str(
            r#"{"+30% to Fire Resistance":0.1,"+45% to Lightning Resistance":0.2}"#,
        )
        .unwrap(),
        ..request(ring(&["+30% to Fire Resistance"]))
    };

    let body = build_query(&request, &stats(), Sort::Price).unwrap().body;

    let expected = json!({ "type": "count", "value": { "min": 1 }, "filters": [{ "id": FIRE }] });
    assert_eq!(body["query"]["stats"][0], expected);
}
