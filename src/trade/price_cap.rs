use super::rates::currency_id;
use super::{Budget, Currency, Listing, Price, Rates};
use serde_json::{Value, json};

/// poe.ninja's rates differ a little from the trade site's, so a listing at exactly the max stays in.
const RATE_MARGIN: f64 = 1.02;
/// The trade site values a divine up to 6% above poe.ninja; within_cap drops what this lets in over the cap.
const SITE_MARGIN: f64 = 1.1;
/// Converting through divines can land a hair above the exact amount.
const ROUNDING: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PriceCap {
    Exact(Budget),
    ExaltedEquivalent(f64),
    /// Exalted worth of the budget by poe.ninja's rate, wider for the site and rechecked by within_cap.
    Converted(f64),
}

/// The budget's value in exalted, any currency; with no rate known, only the budget's own currency.
pub fn price_cap(budget: Budget, rates: Option<&Rates>) -> PriceCap {
    if budget.currency == Currency::Exalted {
        return rates.map_or(PriceCap::ExaltedEquivalent(budget.max), |_| {
            PriceCap::Converted(budget.max)
        });
    }
    let price = Price {
        amount: budget.max,
        currency: currency_id(budget.currency).to_owned(),
    };
    rates
        .and_then(|rates| rates.convert(&price, Currency::Exalted))
        .map_or(PriceCap::Exact(budget), |max| {
            PriceCap::Converted(max * RATE_MARGIN)
        })
}

/// The site's exalted equivalent counts 1 chaos as 1 exalted, so poe.ninja's rate rechecks the cap.
pub fn within_cap(listing: &Listing, cap: Option<PriceCap>, rates: Option<&Rates>) -> bool {
    let Some(PriceCap::ExaltedEquivalent(max) | PriceCap::Converted(max)) = cap else {
        return true;
    };
    let exalted = listing
        .price
        .as_ref()
        .and_then(|price| rates?.convert(price, Currency::Exalted));
    exalted.is_none_or(|exalted| exalted <= max + ROUNDING)
}

/// The trade_filters.price value; the exalted-equivalent option is the one with no option id.
pub(crate) fn price_filter(cap: PriceCap) -> Value {
    match cap {
        PriceCap::Exact(budget) => json!({ "max": budget.max, "option": budget.currency }),
        PriceCap::ExaltedEquivalent(max) => json!({ "max": max }),
        PriceCap::Converted(max) => json!({ "max": max * SITE_MARGIN }),
    }
}

#[cfg(test)]
#[path = "price_cap_tests.rs"]
mod tests;
