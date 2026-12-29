use super::*;

fn rates() -> Rates {
    Rates::from_ninja_json(r#"{"lines":[{"id":"exalted","primaryValue":0.010765}]}"#).unwrap()
}

fn budget(max: f64, currency: Currency) -> Budget {
    Budget { max, currency }
}

#[test]
fn max_50_exalted_is_exalted_equivalent_50() {
    let cap = price_cap(budget(50.0, Currency::Exalted), None);

    assert_eq!(cap, PriceCap::ExaltedEquivalent(50.0));
}

#[test]
fn max_95_exalted_with_known_rates_is_converted_so_a_divine_at_92_89_is_not_cut() {
    let cap = price_cap(budget(95.0, Currency::Exalted), Some(&rates()));

    assert_eq!(cap, PriceCap::Converted(95.0));
}

#[test]
fn a_converted_94_75_cap_asks_the_site_for_10_percent_more() {
    let filter = price_filter(PriceCap::Converted(94.75));

    assert!((filter["max"].as_f64().unwrap() - 104.225).abs() < 1e-6);
    assert_eq!(filter.get("option"), None);
}

#[test]
fn a_listing_over_a_converted_cap_is_dropped_even_though_the_site_returned_it() {
    let cap = Some(PriceCap::Converted(10.0));
    let within = |amount| {
        within_cap(
            &listed_at(amount, "exalted"),
            cap,
            Some(&chaos_at_5_exalted()),
        )
    };

    assert_eq!([within(10.0), within(10.5)], [true, false]);
}

#[test]
fn max_1_divine_at_0_010765_per_exalted_is_92_89_plus_2_percent_94_75() {
    let cap = price_cap(budget(1.0, Currency::Divine), Some(&rates()));

    let PriceCap::Converted(max) = cap else {
        panic!("got {cap:?}");
    };
    assert!((max - 94.75).abs() < 0.01, "got {max}");
}

#[test]
fn max_1_divine_without_rates_is_exact_1_divine() {
    let cap = price_cap(budget(1.0, Currency::Divine), None);

    assert_eq!(cap, PriceCap::Exact(budget(1.0, Currency::Divine)));
}

#[test]
fn exalted_equivalent_92_89_filter_is_max_92_89_with_no_option() {
    assert_eq!(
        price_filter(PriceCap::ExaltedEquivalent(92.89)),
        json!({ "max": 92.89 })
    );
}

fn chaos_at_5_exalted() -> Rates {
    Rates::from_ninja_json(
        r#"{"lines":[{"id":"exalted","primaryValue":0.01},{"id":"chaos","primaryValue":0.05}]}"#,
    )
    .unwrap()
}

fn listed_at(amount: f64, currency: &str) -> Listing {
    Listing {
        price: Some(Price {
            amount,
            currency: currency.to_owned(),
        }),
        ..super::super::test_listing::listing("a")
    }
}

#[test]
fn three_chaos_at_5_exalted_each_is_over_a_10_exalted_cap() {
    let cap = Some(PriceCap::ExaltedEquivalent(10.0));

    assert!(!within_cap(
        &listed_at(3.0, "chaos"),
        cap,
        Some(&chaos_at_5_exalted())
    ));
}

#[test]
fn two_chaos_at_5_exalted_each_is_exactly_a_10_exalted_cap() {
    let cap = Some(PriceCap::ExaltedEquivalent(10.0));

    assert!(within_cap(
        &listed_at(2.0, "chaos"),
        cap,
        Some(&chaos_at_5_exalted())
    ));
}

#[test]
fn ten_exalted_is_within_a_10_exalted_cap() {
    let cap = Some(PriceCap::ExaltedEquivalent(10.0));

    assert!(within_cap(
        &listed_at(10.0, "exalted"),
        cap,
        Some(&chaos_at_5_exalted())
    ));
}

#[test]
fn a_listing_is_kept_when_rates_are_unknown() {
    let cap = Some(PriceCap::ExaltedEquivalent(10.0));

    assert!(within_cap(&listed_at(99.0, "chaos"), cap, None));
}

#[test]
fn a_listing_is_kept_when_there_is_no_cap() {
    assert!(within_cap(
        &listed_at(99.0, "chaos"),
        None,
        Some(&chaos_at_5_exalted())
    ));
}

#[test]
fn exact_50_exalted_filter_is_max_50_option_exalted() {
    let cap = PriceCap::Exact(budget(50.0, Currency::Exalted));

    assert_eq!(
        price_filter(cap),
        json!({ "max": 50.0, "option": "exalted" })
    );
}
