use super::*;

fn req_filters(max_level: Option<u8>) -> Value {
    let request = SearchRequest {
        max_level,
        ..request(ring(&FIRE_AND_LIFE))
    };
    let body = build_query(&request, &stats(), Sort::Price).unwrap().body;
    body["query"]["filters"]["req_filters"].clone()
}

#[test]
fn max_level_39_searches_req_filters_lvl_max_39() {
    assert_eq!(
        req_filters(Some(39)),
        json!({ "filters": { "lvl": { "max": 39 } } })
    );
}

#[test]
fn no_max_level_sends_no_req_filters() {
    assert_eq!(req_filters(None), Value::Null);
}
