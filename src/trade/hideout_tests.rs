use super::*;
use crate::trade::test_listing::listing;
use crate::trade::{Listing, SearchIds};
use std::cell::RefCell;

struct FakeSite {
    fetched: Vec<Listing>,
    fetch_calls: RefCell<Vec<(Vec<String>, String)>>,
    whispers: RefCell<Vec<String>>,
}

impl FakeSite {
    fn new(fetched: Vec<Listing>) -> Self {
        Self {
            fetched,
            fetch_calls: RefCell::new(Vec::new()),
            whispers: RefCell::new(Vec::new()),
        }
    }
}

impl TradeApi for FakeSite {
    fn search(&self, _league: &str, _body: &serde_json::Value) -> Result<SearchIds, TradeError> {
        unreachable!("a visit never searches")
    }

    fn fetch(&self, ids: &[String], query_id: &str) -> Result<Vec<Listing>, TradeError> {
        self.fetch_calls
            .borrow_mut()
            .push((ids.to_vec(), query_id.to_owned()));
        Ok(self.fetched.clone())
    }

    fn whisper(&self, token: &str) -> Result<(), TradeError> {
        self.whispers.borrow_mut().push(token.to_owned());
        Ok(())
    }
}

fn with_token(token: &str) -> Listing {
    Listing {
        hideout_token: Some(token.to_owned()),
        ..listing("abc")
    }
}

#[test]
fn refetch_asks_for_listing_abc_under_query_q1() {
    let site = FakeSite::new(vec![with_token("tok")]);

    visit_hideout(&site, "abc", "q1").unwrap();

    assert_eq!(
        *site.fetch_calls.borrow(),
        [(vec!["abc".to_owned()], "q1".to_owned())]
    );
}

#[test]
fn listing_with_token_tok_sends_whisper_tok() {
    let site = FakeSite::new(vec![with_token("tok")]);

    visit_hideout(&site, "abc", "q1").unwrap();

    assert_eq!(*site.whispers.borrow(), ["tok"]);
}

#[test]
fn sold_listing_gives_no_hideout() {
    let site = FakeSite::new(Vec::new());

    let result = visit_hideout(&site, "abc", "q1");

    assert!(matches!(result, Err(TradeError::NoHideout)));
}

#[test]
fn sold_listing_sends_no_whisper() {
    let site = FakeSite::new(Vec::new());

    let _ = visit_hideout(&site, "abc", "q1");

    assert!(site.whispers.borrow().is_empty());
}

#[test]
fn listing_without_token_gives_no_hideout() {
    let site = FakeSite::new(vec![listing("abc")]);

    let result = visit_hideout(&site, "abc", "q1");

    assert!(matches!(result, Err(TradeError::NoHideout)));
}

#[test]
fn refetch_returning_another_listing_gives_no_hideout() {
    let other = Listing {
        hideout_token: Some("tok".to_owned()),
        ..listing("other")
    };
    let site = FakeSite::new(vec![other]);

    let result = visit_hideout(&site, "abc", "q1");

    assert!(matches!(result, Err(TradeError::NoHideout)));
}
