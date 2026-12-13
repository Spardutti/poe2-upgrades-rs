use super::rates::currency_id;
use super::{Budget, Currency, Price, Rates};
use serde_json::{Value, json};

/// poe.ninja's rates differ a little from the trade site's, so a listing at exactly the max stays in.
const RATE_MARGIN: f64 = 1.02;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PriceCap {
    Exact(Budget),
    ExaltedEquivalent(f64),
}

/// The budget's value in exalted, any currency; with no rate known, only the budget's own currency.
pub fn price_cap(budget: Budget, rates: Option<&Rates>) -> PriceCap {
    if budget.currency == Currency::Exalted {
        return PriceCap::ExaltedEquivalent(budget.max);
    }
    let price = Price {
        amount: budget.max,
        currency: currency_id(budget.currency).to_owned(),
    };
    rates
        .and_then(|rates| rates.convert(&price, Currency::Exalted))
        .map_or(PriceCap::Exact(budget), |max| {
            PriceCap::ExaltedEquivalent(max * RATE_MARGIN)
        })
}

/// The trade_filters.price value; the exalted-equivalent option is the one with no option id.
pub(crate) fn price_filter(cap: PriceCap) -> Value {
    match cap {
        PriceCap::Exact(budget) => json!({ "max": budget.max, "option": budget.currency }),
        PriceCap::ExaltedEquivalent(max) => json!({ "max": max }),
    }
}

#[cfg(test)]
mod tests {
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
    fn max_1_divine_at_0_010765_per_exalted_is_92_89_plus_2_percent_94_75() {
        let cap = price_cap(budget(1.0, Currency::Divine), Some(&rates()));

        let PriceCap::ExaltedEquivalent(max) = cap else {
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

    #[test]
    fn exact_50_exalted_filter_is_max_50_option_exalted() {
        let cap = PriceCap::Exact(budget(50.0, Currency::Exalted));

        assert_eq!(
            price_filter(cap),
            json!({ "max": 50.0, "option": "exalted" })
        );
    }
}
