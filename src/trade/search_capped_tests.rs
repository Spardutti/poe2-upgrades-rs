use super::*;

const WORN_FIRE_RES_30_AT_2_A_POINT: f64 = 60.0;

fn weighted() -> SearchRequest {
    let mut request = request(Rarity::Rare);
    request.weights =
        serde_json::from_value(serde_json::json!({ "+30% to Fire Resistance": 2.0 })).unwrap();
    request
}

fn found_as(query_id: &str, count: usize, total: u32) -> Result<SearchIds, TradeError> {
    Ok(SearchIds {
        query_id: query_id.to_owned(),
        ids: (0..count).map(|n| format!("{query_id}-{n}")).collect(),
        total,
    })
}

fn no_plain() -> Result<SearchIds, TradeError> {
    found_as("plain", 0, 0)
}

fn floors_sent(site: &FakeSite) -> Vec<Option<f64>> {
    let floor = |body: &Value| {
        let min = body["query"]["stats"][0]["value"]["min"].as_f64();
        min.map(|min| (min * 1000.0).round() / 1000.0)
    };
    site.sent.borrow().iter().map(floor).collect()
}

#[test]
fn a_search_at_the_2000_cap_asks_again_for_your_items_score_or_better() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("floored", 100, 100),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((outcome.query_id.as_str(), outcome.total), ("floored", 100));
    assert_eq!(
        floors_sent(&site),
        vec![None, Some(WORN_FIRE_RES_30_AT_2_A_POINT), None]
    );
}

#[test]
fn a_search_finding_1999_is_not_capped_and_is_kept() {
    let site = FakeSite::new(vec![found_as("whole", 100, 1999), no_plain()]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "whole");
}

#[test]
fn fewer_than_100_above_your_score_lowers_the_floor_to_90_then_75_percent() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 3, 3),
        found_as("at90", 99, 99),
        found_as("at75", 100, 400),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "at75");
    assert_eq!(
        floors_sent(&site),
        vec![None, Some(60.0), Some(54.0), Some(45.0), None]
    );
}

#[test]
fn nothing_above_any_floor_keeps_the_capped_search() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 0, 0),
        found_as("at90", 0, 0),
        found_as("at75", 0, 0),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((outcome.query_id.as_str(), outcome.total), ("capped", 2000));
}

#[test]
fn a_lower_floor_that_is_capped_again_keeps_the_12_found_above_it() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 12, 12),
        found_as("at90", 100, 2000),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((outcome.query_id.as_str(), outcome.total), ("own", 12));
}

#[test]
fn a_blank_item_scores_0_so_a_capped_search_is_kept() {
    let mut request = weighted();
    request.target.explicits.clear();
    let site = FakeSite::new(vec![found_as("capped", 100, 2000), no_plain()]);

    let outcome = run_search(&site, &stats(), &request).unwrap();

    assert_eq!(outcome.query_id, "capped");
}

#[test]
fn a_capped_search_with_no_weights_is_kept() {
    let site = FakeSite::new(vec![found_as("capped", 100, 2000)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(outcome.query_id, "capped");
}

#[test]
fn a_fire_res_30_ring_still_scores_60_when_the_search_weighs_the_45_top_roll() {
    let mut request = weighted();
    request.weights = serde_json::from_value(serde_json::json!({
        "+30% to Fire Resistance": 2.0, "+45% to Fire Resistance": 2.0
    }))
    .unwrap();
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("floored", 100, 100),
        no_plain(),
    ]);

    run_search(&site, &stats(), &request).unwrap();

    assert_eq!(floors_sent(&site)[1], Some(WORN_FIRE_RES_30_AT_2_A_POINT));
}

#[path = "search_raised_tests.rs"]
mod raised;

#[test]
fn r3_your_25_slower_leech_takes_25_off_the_floor_when_faster_leech_is_worth_1() {
    let stats = StatIndex::from_json(
        r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.stat_3372524247","text":"#% to Fire Resistance"},
            {"id":"explicit.leech","text":"Leech Life #% faster"}]}]}"##,
    )
    .unwrap();
    let mut request = weighted();
    let slower = "Leech Life 25% slower";
    request.target.explicits.push(slower.to_owned());
    request.weights = serde_json::from_value(serde_json::json!({
        "+30% to Fire Resistance": 2.0, slower: 0.0, "Leech Life 25% faster": 1.0
    }))
    .unwrap();
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("floored", 100, 100),
        no_plain(),
    ]);

    run_search(&site, &stats, &request).unwrap();

    assert_eq!(floors_sent(&site)[1], Some(35.0));
}
