use super::*;
use crate::trade::ModWeights;
use crate::trade::test_listing::listing;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::VecDeque;

struct FakeSite {
    searches: RefCell<VecDeque<Result<SearchIds, TradeError>>>,
    sent: RefCell<Vec<Value>>,
    fetch_sizes: RefCell<Vec<usize>>,
    rate_limit_on_fetch: Option<usize>,
}

impl FakeSite {
    fn new(searches: Vec<Result<SearchIds, TradeError>>) -> Self {
        Self {
            searches: RefCell::new(searches.into()),
            sent: RefCell::new(Vec::new()),
            fetch_sizes: RefCell::new(Vec::new()),
            rate_limit_on_fetch: None,
        }
    }
}

impl TradeApi for FakeSite {
    fn search(&self, _league: &str, body: &Value) -> Result<SearchIds, TradeError> {
        self.sent.borrow_mut().push(body.clone());
        self.searches
            .borrow_mut()
            .pop_front()
            .expect("the test queued enough searches")
    }

    fn fetch(&self, ids: &[String], _query_id: &str) -> Result<Vec<Listing>, TradeError> {
        self.fetch_sizes.borrow_mut().push(ids.len());
        if self.rate_limit_on_fetch == Some(self.fetch_sizes.borrow().len()) {
            return Err(TradeError::RateLimited { wait_secs: 60 });
        }
        Ok(ids.iter().map(|id| listing(id)).collect())
    }

    fn whisper(&self, _token: &str) -> Result<(), TradeError> {
        unreachable!("a search never travels")
    }
}

fn found(count: usize, total: u32) -> Result<SearchIds, TradeError> {
    Ok(SearchIds {
        query_id: "q1".to_owned(),
        ids: (0..count).map(|n| format!("id{n}")).collect(),
        total,
    })
}

fn stats() -> StatIndex {
    let json = r##"{"result":[{"id":"explicit","entries":[{"id":"explicit.stat_3372524247","text":"#% to Fire Resistance"}]}]}"##;
    StatIndex::from_json(json).unwrap()
}

fn request(rarity: Rarity) -> SearchRequest {
    SearchRequest {
        league: "Standard".to_owned(),
        target: SlotItem {
            item_level: None,
            defences: Default::default(),
            requirements: Default::default(),
            rarity,
            name: "Gale Loop".to_owned(),
            base: "Sapphire Ring".to_owned(),
            base_level: 0,
            item_type: "Ring".to_owned(),
            enchants: Vec::new(),
            runes: Vec::new(),
            sockets: 0,
            implicits: Vec::new(),
            explicits: vec!["+30% to Fire Resistance".to_owned()],
            same_kind_bases: Vec::new(),
            sub_type: None,
        },
        budget: None,
        sellers: Sellers::All,
        max_level: None,
        min_move_speed: None,
        base: BaseMode::Any,
        weights: ModWeights::default(),
        must_have: Vec::new(),
        avoid: Vec::new(),
        min_spirit: None,
        resist_needs: Default::default(),
    }
}

fn sorts_sent(site: &FakeSite) -> Vec<Value> {
    site.sent
        .borrow()
        .iter()
        .map(|body| body["sort"].clone())
        .collect()
}

#[test]
fn too_complex_on_likeness_retries_by_price_and_reports_sort_price() {
    let site = FakeSite::new(vec![Err(TradeError::TooComplex), found(3, 3)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(
        (outcome.sort, sorts_sent(&site)),
        (
            Sort::Price,
            vec![
                serde_json::json!({ "statgroup.0": "desc" }),
                serde_json::json!({ "price": "asc" })
            ]
        )
    );
}

#[test]
fn likeness_that_works_reports_sort_likeness_after_1_search() {
    let site = FakeSite::new(vec![found(3, 3)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(
        (outcome.sort, site.sent.borrow().len()),
        (Sort::Likeness, 1)
    );
}

#[test]
fn unique_target_searches_once_by_price() {
    let site = FakeSite::new(vec![found(3, 3)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Unique)).unwrap();

    assert_eq!((outcome.sort, site.sent.borrow().len()), (Sort::Price, 1));
}

#[test]
fn ids_25_are_fetched_in_batches_of_10_10_5() {
    let site = FakeSite::new(vec![found(25, 25)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(
        (outcome.listings.len(), site.fetch_sizes.borrow().clone()),
        (25, vec![10, 10, 5])
    );
}

#[test]
fn ids_past_100_are_not_fetched() {
    let site = FakeSite::new(vec![found(101, 500)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!(outcome.listings.len(), 100);
}

#[test]
fn rate_limit_on_second_fetch_keeps_first_10_and_wait_60() {
    let mut site = FakeSite::new(vec![found(25, 25)]);
    site.rate_limit_on_fetch = Some(2);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!((outcome.listings.len(), outcome.wait_secs), (10, Some(60)));
}

#[test]
fn rate_limit_on_search_is_an_error() {
    let site = FakeSite::new(vec![Err(TradeError::RateLimited { wait_secs: 30 })]);

    let result = run_search(&site, &stats(), &request(Rarity::Rare));

    assert!(matches!(
        result,
        Err(TradeError::RateLimited { wait_secs: 30 })
    ));
}

#[test]
fn total_540_from_the_site_is_kept() {
    let site = FakeSite::new(vec![found(3, 540)]);

    let outcome = run_search(&site, &stats(), &request(Rarity::Rare)).unwrap();

    assert_eq!((outcome.total, outcome.wait_secs), (540, None));
}

#[path = "search_level_tests.rs"]
mod level;

#[path = "search_empty_tests.rs"]
mod empty;

#[path = "search_plain_tests.rs"]
mod plain;
