use super::*;
use crate::pob::PobPaths;
use crate::trade::{Currency, SearchIds, Sellers, test_listing};
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

const RARITY: &str = "#% increased Rarity of Items found";
const RARITY_ID: &str = "explicit.stat_3917489142";

type Search = Result<Vec<Listing>, TradeError>;

/// Answers each search with the next queued listings.
#[derive(Debug)]
struct FakeSite {
    queued: RefCell<Vec<Search>>,
    fetched: RefCell<Vec<Listing>>,
    sent: RefCell<Vec<Value>>,
}

impl FakeSite {
    fn new(mut searches: Vec<Search>) -> Self {
        searches.reverse();
        Self {
            queued: RefCell::new(searches),
            fetched: RefCell::default(),
            sent: RefCell::default(),
        }
    }

    /// The goal's minimum in each search that asked for one.
    fn minimums(&self) -> Vec<f64> {
        let sent = self.sent.borrow();
        let groups = sent
            .iter()
            .filter_map(|body| body["query"]["stats"].as_array())
            .flatten();
        groups
            .filter(|group| group["filters"][0]["id"] == RARITY_ID)
            .filter_map(|group| group["value"]["min"].as_f64())
            .collect()
    }
}

impl TradeApi for FakeSite {
    fn search(&self, _league: &str, body: &Value) -> Result<SearchIds, TradeError> {
        self.sent.borrow_mut().push(body.clone());
        let found = self.queued.borrow_mut().pop().unwrap_or(Ok(Vec::new()))?;
        let ids: Vec<String> = found.iter().map(|listing| listing.id.clone()).collect();
        self.fetched.borrow_mut().extend(found);
        Ok(SearchIds {
            query_id: "q1".to_owned(),
            total: ids.len() as u32,
            ids,
        })
    }

    fn fetch(&self, ids: &[String], _query_id: &str) -> Result<Vec<Listing>, TradeError> {
        let fetched = self.fetched.borrow();
        let wanted = fetched.iter().filter(|listing| ids.contains(&listing.id));
        Ok(wanted.cloned().collect())
    }

    fn whisper(&self, _token: &str) -> Result<(), TradeError> {
        unreachable!("a goal search never travels")
    }
}

fn listing(id: &str, base: &str, explicits: &[&str]) -> Listing {
    let mods = explicits.join("\n");
    Listing {
        name: id.to_owned(),
        base: base.to_owned(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        item_text: format!("Rarity: Rare\n{id}\n{base}\n--------\n{mods}"),
        ..test_listing::listing(id)
    }
}

/// Enough resistance alone to cap the fixture build, with rarity% on it.
fn ring(id: &str, rarity: u32) -> Listing {
    let rarity = format!("{rarity}% increased Rarity of Items found");
    listing(
        id,
        "Gold Ring",
        &[&rarity, "+150% to all Elemental Resistances"],
    )
}

fn project() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn form(total: f64, slots: &[&str]) -> GoalForm {
    GoalForm {
        current_code: fs::read_to_string(project().join("tests/fixtures/build.txt")).unwrap(),
        resist_penalty: None,
        template: RARITY.to_owned(),
        total,
        slots: slots.iter().map(|slot| (*slot).to_owned()).collect(),
        league: "Standard".to_owned(),
        budget: None,
        currency: Currency::Divine,
        sellers: Sellers::All,
    }
}

fn reply(site: &FakeSite, form: &GoalForm) -> Result<GoalReply, String> {
    let json = format!(
        r##"{{"result":[{{"id":"explicit","entries":[{{"id":"{RARITY_ID}","text":"{RARITY}"}},{{"id":"explicit.stat_3372524247","text":"#% to Fire Resistance"}},{{"id":"explicit.stat_4220027924","text":"#% to Cold Resistance"}}]}}]}}"##
    );
    let run = GoalRun {
        worker: &PobWorker::spawn(PobPaths::in_project(&project())),
        api: site,
        stats: &StatIndex::from_json(&json).unwrap(),
        weights: &WeightCache::load(std::env::temp_dir().join("goal-run-tests.json")),
        rates: None,
        form,
    };
    run.reply(&|_| {})
}

fn names(reply: GoalReply) -> Vec<Vec<String>> {
    let GoalReply::Found { sets, .. } = reply else {
        panic!("expected sets, got {reply:?}");
    };
    let names = |set: GoalSet| set.items.into_iter().map(|item| item.listing.name);
    sets.into_iter().map(|set| names(set).collect()).collect()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_a_ring_with_40_reaches_40_and_one_with_39_is_not_shown() {
    let site = FakeSite::new(vec![Ok(vec![ring("Forty", 40), ring("Short", 39)])]);

    let found = reply(&site, &form(40.0, &["Ring 1"])).unwrap();

    assert_eq!(names(found), [["Forty"]]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r10_a_goal_of_90_with_40_in_reach_says_40_and_asked_for_90() {
    let site = FakeSite::new(vec![Ok(vec![ring("Forty", 40)])]);

    let found = reply(&site, &form(90.0, &["Ring 1"])).unwrap();

    assert_eq!(found, GoalReply::OutOfReach { most: 40.0 });
    assert_eq!(site.minimums().first(), Some(&90.0));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r11_a_rate_limit_before_any_listing_is_an_error_that_says_the_wait() {
    let site = FakeSite::new(vec![Err(TradeError::RateLimited { wait_secs: 60 })]);

    let error = reply(&site, &form(40.0, &["Ring 1"])).unwrap_err();

    assert_eq!(error, "the trade site asks us to wait 60 s");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r3_a_ring_and_a_helmet_go_on_together_and_reach_70() {
    let hat = listing(
        "Hat",
        "Ancestral Tiara",
        &["30% increased Rarity of Items found"],
    );
    let site = FakeSite::new(vec![Ok(vec![ring("Forty", 40)]), Ok(vec![hat])]);

    let found = reply(&site, &form(70.0, &["Ring 1", "Helmet"])).unwrap();

    assert_eq!(names(found), [["Forty", "Hat"]]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn a_search_too_complex_for_the_site_is_sent_again_with_the_goal_alone() {
    let refused = || Err(TradeError::TooComplex);
    let site = FakeSite::new(vec![refused(), refused(), Ok(vec![ring("Forty", 40)])]);

    let found = reply(&site, &form(40.0, &["Ring 1"])).unwrap();

    assert_eq!(names(found), [["Forty"]]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r11_a_rate_limit_after_the_rings_is_not_called_out_of_reach() {
    let limited = Err(TradeError::RateLimited { wait_secs: 60 });
    let site = FakeSite::new(vec![Ok(vec![ring("Forty", 40)]), limited]);

    let error = reply(&site, &form(70.0, &["Ring 1", "Helmet"])).unwrap_err();

    assert_eq!(error, "the trade site asks us to wait 60 s");
}
