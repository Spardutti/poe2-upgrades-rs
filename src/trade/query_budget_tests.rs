use super::*;

#[test]
fn budget_50_exalted_becomes_price_max_50_option_exalted() {
    let mut request = request(ring(&FIRE_AND_LIFE));
    request.budget = Some(Budget {
        max: 50.0,
        currency: Currency::Exalted,
    });

    let body = build_query(&request, &stats(), Sort::Price).unwrap().body;

    assert_eq!(
        body["query"]["filters"]["trade_filters"]["filters"]["price"],
        json!({ "max": 50.0, "option": "exalted" })
    );
}

#[test]
fn no_budget_leaves_out_trade_filters() {
    let body = body(ring(&FIRE_AND_LIFE), Sort::Price);

    assert_eq!(body["query"]["filters"]["trade_filters"], Value::Null);
}
