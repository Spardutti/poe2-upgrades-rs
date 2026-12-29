use super::*;

#[test]
fn thousands_above_your_score_raise_the_floor_by_20_percent_until_the_cap_is_cleared() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 100, 2000),
        found_as("at120", 100, 2000),
        found_as("at144", 100, 700),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "at144");
    assert_eq!(
        floors_sent(&site),
        vec![None, Some(60.0), Some(72.0), Some(86.4), None]
    );
}

#[test]
fn a_raised_floor_that_finds_2_tries_halfway_and_takes_the_150_there() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 100, 2000),
        found_as("at120", 2, 2),
        found_as("at110", 100, 150),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "at110");
    assert_eq!(
        floors_sent(&site),
        vec![None, Some(60.0), Some(72.0), Some(66.0), None]
    );
}

#[test]
fn a_halfway_floor_capped_again_keeps_the_40_found_above_it() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 100, 2000),
        found_as("at120", 2, 2),
        found_as("at110", 100, 2000),
        found_as("at115", 40, 40),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "at115");
}

#[test]
fn raised_floors_that_find_nothing_keep_the_search_below_them() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 100, 2000),
        found_as("at120", 0, 0),
        found_as("at110", 0, 0),
        found_as("at105", 0, 0),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "own");
}

#[test]
fn a_rate_limit_on_a_floor_search_keeps_the_100_found_and_reports_wait_30() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        Err(TradeError::RateLimited { wait_secs: 30 }),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!((outcome.listings.len(), outcome.wait_secs), (100, Some(30)));
}

#[test]
fn a_floor_still_capped_after_3_raises_keeps_the_highest_one() {
    let site = FakeSite::new(vec![
        found_as("capped", 100, 2000),
        found_as("own", 100, 2000),
        found_as("raise1", 100, 2000),
        found_as("raise2", 100, 2000),
        found_as("raise3", 100, 2000),
        no_plain(),
    ]);

    let outcome = run_search(&site, &stats(), &weighted()).unwrap();

    assert_eq!(outcome.query_id, "raise3");
}
