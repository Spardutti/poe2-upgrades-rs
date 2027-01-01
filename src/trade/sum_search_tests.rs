use super::*;
use crate::pob::SlotItem;
use crate::trade::{BaseMode, MinSum, ModWeights, ResistNeeds, Sellers};

const SPIRIT: &str = "explicit.stat_3981240776";

fn stats() -> StatIndex {
    StatIndex::from_json(&format!(
        r##"{{"result":[{{"id":"explicit","entries":[{{"id":"{SPIRIT}","text":"# to Spirit"}}]}}]}}"##
    ))
    .unwrap()
}

fn request(min_sum: Option<f64>) -> SearchRequest {
    SearchRequest {
        league: "Standard".to_owned(),
        target: SlotItem::for_test("Gale Loop"),
        budget: None,
        sellers: Sellers::InstantBuyout,
        max_level: None,
        min_move_speed: None,
        base: BaseMode::Similar,
        weights: ModWeights::default(),
        must_have: Vec::new(),
        avoid: Vec::new(),
        min_sum: min_sum.map(|min| MinSum {
            template: "# to Spirit".to_owned(),
            min,
        }),
        min_spirit: None,
        resist_needs: ResistNeeds::default(),
    }
}

fn spirit_30() -> Value {
    json!({
        "type": "weight",
        "value": { "min": 30.0 },
        "filters": [{ "id": SPIRIT, "value": { "weight": 1.0 } }]
    })
}

#[test]
fn a_ring_with_30_spirit_is_searched_by_that_alone_cheapest_first() {
    let body = sum_query(&stats(), &request(Some(30.0))).unwrap();

    assert_eq!(
        body,
        json!({
            "query": {
                "status": { "option": "securable" },
                "stats": [spirit_30()],
                "filters": {
                    "type_filters": { "filters": { "category": { "option": "accessory.ring" } } }
                }
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn a_helmet_is_searched_on_any_base() {
    let mut request = request(Some(30.0));
    request.target.item_type = "Helmet".to_owned();
    request.target.sub_type = Some("Energy Shield".to_owned());

    let body = sum_query(&stats(), &request).unwrap();

    assert_eq!(
        body["query"]["filters"],
        json!({ "type_filters": { "filters": { "category": { "option": "armour.helmet" } } } })
    );
}

#[test]
fn boots_keep_their_movement_speed() {
    let request = SearchRequest {
        min_move_speed: Some(30.0),
        ..request(Some(30.0))
    };

    let body = sum_query(&stats(), &request).unwrap();

    assert_eq!(
        body["query"]["stats"],
        json!([spirit_30(), speed_group(30.0)])
    );
}

#[test]
fn without_a_sum_to_ask_for_the_search_stays_too_complex() {
    assert!(matches!(
        sum_query(&stats(), &request(None)),
        Err(TradeError::TooComplex)
    ));
}
