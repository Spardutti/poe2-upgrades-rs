use super::*;

fn base_type(same_base: bool) -> Value {
    let request = SearchRequest {
        same_base,
        ..request(ring(&FIRE_AND_LIFE))
    };
    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;
    body["query"]["type"].clone()
}

#[test]
fn same_base_searches_type_sapphire_ring() {
    assert_eq!(base_type(true), json!("Sapphire Ring"));
}

#[test]
fn any_base_sends_no_type() {
    assert_eq!(base_type(false), Value::Null);
}
