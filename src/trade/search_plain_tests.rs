use super::*;

#[path = "search_capped_tests.rs"]
mod capped;

const FIRE_RES: &str = "+30% to Fire Resistance";

fn weighted() -> SearchRequest {
    let mut request = request(Rarity::Rare);
    request.weights = serde_json::from_value(serde_json::json!({ FIRE_RES: 2.0 })).unwrap();
    request
}

fn found_as(query_id: &str, ids: std::ops::Range<usize>) -> Result<SearchIds, TradeError> {
    Ok(SearchIds {
        query_id: query_id.to_owned(),
        total: ids.len() as u32,
        ids: ids.map(|n| format!("id{n}")).collect(),
    })
}

fn first_weight(body: &Value) -> f64 {
    body["query"]["stats"][0]["filters"][0]["value"]["weight"]
        .as_f64()
        .unwrap()
}

fn ids_of(outcome: &SearchOutcome) -> Vec<&str> {
    outcome.listings.iter().map(|l| l.id.as_str()).collect()
}

#[test]
fn weights_set_sends_a_second_search_weighing_fire_res_30_at_1_over_30() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 3..5)]);

    run_search(&site, &stats(), &weighted()).unwrap();

    let weights: Vec<f64> = site.sent.borrow().iter().map(first_weight).collect();
    assert_eq!(weights, vec![2.0, 1.0 / 30.0]);
}

#[test]
fn no_weights_sends_1_search() {
    let site = FakeSite::new(vec![found_as("q1", 0..3)]);

    run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(site.sent.borrow().len(), 1);
}

#[test]
fn price_fallback_after_too_complex_sends_no_plain_search() {
    let site = FakeSite::new(vec![Err(TradeError::TooComplex), found_as("q1", 0..3)]);

    run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(site.sent.borrow().len(), 2);
}

#[test]
fn plain_ids_id0_to_id4_after_first_id0_to_id2_fetch_only_id3_id4() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 0..5)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(ids_of(&outcome), vec!["id0", "id1", "id2", "id3", "id4"]);
}

#[test]
fn plain_search_with_30_new_ids_fetches_all_30() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 3..33)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.listings.len(), 33);
}

#[test]
fn plain_search_with_31_new_ids_fetches_30() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 3..34)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(
        (outcome.listings.len(), site.fetch_sizes.borrow().clone()),
        (33, vec![3, 10, 10, 10])
    );
}

#[test]
fn plain_search_with_no_new_ids_fetches_nothing_more() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 0..3)]);

    run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(site.fetch_sizes.borrow().clone(), vec![3]);
}

#[test]
fn plain_search_too_complex_keeps_the_first_3_listings() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), Err(TradeError::TooComplex)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(ids_of(&outcome), vec!["id0", "id1", "id2"]);
}

#[test]
fn first_fetches_rate_limited_sends_no_plain_search() {
    let mut site = FakeSite::new(vec![found_as("q1", 0..25)]);
    site.rate_limit_on_fetch = Some(2);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((site.sent.borrow().len(), outcome.wait_secs), (1, Some(60)));
}

#[test]
fn each_listing_carries_the_query_id_of_the_search_that_found_it() {
    let site = FakeSite::new(vec![found_as("first", 0..1), found_as("plain", 1..2)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    let tagged: Vec<(&str, &str)> = outcome
        .listings
        .iter()
        .map(|l| (l.id.as_str(), l.query_id.as_str()))
        .collect();
    assert_eq!(tagged, vec![("id0", "first"), ("id1", "plain")]);
}

#[test]
fn plain_fetch_rate_limited_keeps_13_listings_and_reports_wait_60() {
    let mut site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 3..33)]);
    site.rate_limit_on_fetch = Some(3);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((outcome.listings.len(), outcome.wait_secs), (13, Some(60)));
}

#[test]
fn plain_search_rate_limited_reports_wait_30() {
    let limited = Err(TradeError::RateLimited { wait_secs: 30 });
    let site = FakeSite::new(vec![found_as("q1", 0..3), limited]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.wait_secs, Some(30));
}

#[test]
fn plain_search_adding_30_new_ids_to_a_total_of_3_reports_total_33() {
    let site = FakeSite::new(vec![found_as("q1", 0..3), found_as("q2", 3..33)]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.total, 33);
}

#[test]
fn a_blank_item_that_is_too_complex_searches_its_best_rollable_line_by_price() {
    let site = FakeSite::new(vec![Err(TradeError::TooComplex), found_as("q1", 0..3)]);
    let mut request = weighted();
    request.target.explicits.clear();

    let outcome = run_search(&site, &stats(), &request).unwrap();

    let price_group = site.sent.borrow()[1]["query"]["stats"][0]["type"].clone();
    assert_eq!((outcome.listings.len(), price_group), (3, "count".into()));
}
