use super::*;

fn status(sellers: Sellers) -> Value {
    let request = SearchRequest {
        sellers,
        ..request(ring(&FIRE_AND_LIFE))
    };
    let body = build_query(&request, &stats(), Sort::Price).unwrap().body;
    body["query"]["status"].clone()
}

#[test]
fn instant_buyout_searches_status_securable() {
    assert_eq!(
        status(Sellers::InstantBuyout),
        json!({ "option": "securable" })
    );
}

#[test]
fn all_sellers_searches_status_available() {
    assert_eq!(status(Sellers::All), json!({ "option": "available" }));
}
