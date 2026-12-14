use super::*;
use crate::trade::test_listing::listing;
use crate::trade::{Listing, SearchIds};
use serde_json::Value;
use std::cell::RefCell;

struct FakeSite {
    ids: Vec<String>,
    sent: RefCell<Vec<Value>>,
    fetched: RefCell<usize>,
}

impl TradeApi for FakeSite {
    fn search(&self, _league: &str, body: &Value) -> Result<SearchIds, TradeError> {
        self.sent.borrow_mut().push(body.clone());
        Ok(SearchIds {
            query_id: "q".to_owned(),
            ids: self.ids.clone(),
            total: self.ids.len() as u32,
        })
    }

    fn fetch(&self, ids: &[String], _query_id: &str) -> Result<Vec<Listing>, TradeError> {
        *self.fetched.borrow_mut() += 1;
        Ok(ids
            .iter()
            .map(|id| Listing {
                icon: Some(format!("{ICON_HOST}{id}.png")),
                ..listing(id)
            })
            .collect())
    }

    fn whisper(&self, _token: &str) -> Result<(), TradeError> {
        unreachable!("an icon lookup never travels")
    }
}

fn site(ids: &[&str]) -> FakeSite {
    FakeSite {
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        sent: RefCell::default(),
        fetched: RefCell::default(),
    }
}

fn query(unique: bool) -> IconQuery {
    IconQuery {
        league: "Standard".to_owned(),
        name: "Yoke of Suffering".to_owned(),
        base: "Bloodstone Amulet".to_owned(),
        unique,
    }
}

#[test]
fn the_same_url_gives_the_same_png_path_twice() {
    let dir = Path::new("/icons");
    let url = "https://web.poecdn.com/a.png";

    let path = icon_path(dir, url);

    assert_eq!(
        (path.clone(), path.parent(), path.extension()),
        (icon_path(dir, url), Some(dir), Some("png".as_ref()))
    );
}

#[test]
fn two_keys_give_two_paths() {
    let dir = Path::new("/icons");

    assert_ne!(icon_path(dir, "Topaz Ring"), icon_path(dir, "Ruby Ring"));
}

#[test]
fn a_poecdn_url_is_allowed() {
    assert!(check_icon_url("https://web.poecdn.com/gen/image/a/b/Ring.png").is_ok());
}

#[test]
fn an_http_poecdn_url_is_refused() {
    assert!(matches!(
        check_icon_url("http://web.poecdn.com/x.png"),
        Err(TradeError::IconHost)
    ));
}

#[test]
fn a_lookalike_host_is_refused() {
    assert!(matches!(
        check_icon_url("https://web.poecdn.com.evil.io/x.png"),
        Err(TradeError::IconHost)
    ));
}

#[test]
fn a_unique_query_for_yoke_of_suffering_returns_the_first_listings_icon() {
    let site = site(&["first", "second"]);

    let url = find_icon_url(&site, &query(true)).unwrap();

    assert_eq!(url.as_deref(), Some("https://web.poecdn.com/first.png"));
    assert_eq!(
        site.sent.borrow()[0]["query"]["name"],
        Value::from("Yoke of Suffering")
    );
}

#[test]
fn a_base_query_searches_the_type_without_a_name() {
    let site = site(&["first"]);

    find_icon_url(&site, &query(false)).unwrap();

    let sent = &site.sent.borrow()[0]["query"];
    assert_eq!(
        (sent["type"].clone(), sent.get("name")),
        (Value::from("Bloodstone Amulet"), None)
    );
}

#[test]
fn a_base_with_no_listings_has_no_icon() {
    let site = site(&[]);

    let url = find_icon_url(&site, &query(false)).unwrap();

    assert_eq!((url, *site.fetched.borrow()), (None, 0));
}
