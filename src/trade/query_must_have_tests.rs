use super::*;
use crate::trade::MinSum;

fn must_have(templates: &[&str]) -> SearchRequest {
    SearchRequest {
        must_have: templates.iter().map(|t| (*t).to_owned()).collect(),
        ..request(ring(&["+30% to Fire Resistance"]))
    }
}

#[test]
fn must_have_spirit_adds_a_count_group_of_both_spirit_ids_last() {
    let body = build_query(&must_have(&["# to Spirit"]), &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({
        "type": "count",
        "value": { "min": 1 },
        "filters": [{ "id": SPIRIT_A }, { "id": SPIRIT_B }]
    });
    let groups = body["query"]["stats"].as_array().unwrap();
    assert_eq!((groups.len(), &groups[1]), (2, &expected));
}

#[test]
fn must_have_the_site_does_not_list_comes_back_skipped() {
    let query = build_query(&must_have(&["# to Nonsense"]), &stats(), Sort::Likeness).unwrap();

    assert_eq!(query.skipped, ["# to Nonsense"]);
}

#[test]
fn min_spirit_55_adds_a_weight_group_of_both_spirit_ids_last() {
    let request = SearchRequest {
        min_spirit: Some(55.0),
        ..request(ring(&["+30% to Fire Resistance"]))
    };

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({
        "type": "weight",
        "value": { "min": 55.0 },
        "filters": [
            { "id": SPIRIT_A, "value": { "weight": 1.0 } },
            { "id": SPIRIT_B, "value": { "weight": 1.0 } }
        ]
    });
    let groups = body["query"]["stats"].as_array().unwrap();
    assert_eq!((groups.len(), &groups[1]), (2, &expected));
}

#[test]
fn min_spirit_without_a_spirit_id_on_the_site_comes_back_skipped() {
    let request = SearchRequest {
        min_spirit: Some(55.0),
        ..request(ring(&["+30% to Fire Resistance"]))
    };
    let no_spirit = StatIndex::from_json(&format!(
        r##"{{"result":[{{"id":"explicit","entries":[{{"id":"{FIRE}","text":"#% to Fire Resistance"}}]}}]}}"##
    ))
    .unwrap();

    let query = build_query(&request, &no_spirit, Sort::Likeness).unwrap();

    assert_eq!(query.skipped, ["+# to Spirit"]);
}

#[test]
fn must_have_chaos_res_also_accepts_its_implicit_id() {
    let json = format!(
        r##"{{"result":[
            {{"id":"explicit","entries":[{{"id":"{FIRE}","text":"#% to Fire Resistance"}},{{"id":"explicit.chaos","text":"#% to Chaos Resistance"}}]}},
            {{"id":"implicit","entries":[{{"id":"implicit.chaos","text":"#% to Chaos Resistance"}}]}}]}}"##
    );
    let stats = StatIndex::from_json(&json).unwrap();

    let body = build_query(
        &must_have(&["#% to Chaos Resistance"]),
        &stats,
        Sort::Likeness,
    )
    .unwrap()
    .body;

    let expected = json!({
        "type": "count",
        "value": { "min": 1 },
        "filters": [{ "id": "explicit.chaos" }, { "id": "implicit.chaos" }]
    });
    let groups = body["query"]["stats"].as_array().unwrap();
    assert_eq!((groups.len(), &groups[1]), (2, &expected));
}

#[test]
fn min_sum_of_55_spirit_adds_a_weight_group_of_both_spirit_ids_last() {
    let request = SearchRequest {
        min_sum: Some(MinSum {
            template: "# to Spirit".to_owned(),
            min: 55.0,
        }),
        ..request(ring(&["+30% to Fire Resistance"]))
    };

    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;

    let expected = json!({
        "type": "weight",
        "value": { "min": 55.0 },
        "filters": [
            { "id": SPIRIT_A, "value": { "weight": 1.0 } },
            { "id": SPIRIT_B, "value": { "weight": 1.0 } }
        ]
    });
    let groups = body["query"]["stats"].as_array().unwrap();
    assert_eq!((groups.len(), &groups[1]), (2, &expected));
}

#[test]
fn min_sum_of_a_mod_the_site_lacks_comes_back_skipped() {
    let request = SearchRequest {
        min_sum: Some(MinSum {
            template: "# to Nonsense".to_owned(),
            min: 1.0,
        }),
        ..request(ring(&["+30% to Fire Resistance"]))
    };

    let query = build_query(&request, &stats(), Sort::Likeness).unwrap();

    assert_eq!(query.skipped, ["# to Nonsense"]);
}
