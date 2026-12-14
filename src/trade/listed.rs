use super::{Currency, Listing, Rates, SearchOutcome};
use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
pub struct PricedListing {
    pub listing: Listing,
    pub price: Option<f64>,
}

/// Swap-weapon results: listed, never scored, because PoB counts your main set only.
#[derive(Debug, PartialEq, Serialize)]
pub struct ListedReport {
    pub query_id: String,
    pub currency: Currency,
    pub total: u32,
    pub listings: Vec<PricedListing>,
}

/// Cheapest first; unknown prices last.
pub fn listed_report(
    found: SearchOutcome,
    rates: Option<&Rates>,
    currency: Currency,
) -> ListedReport {
    let mut listings: Vec<PricedListing> = found
        .listings
        .into_iter()
        .map(|listing| {
            let price = listing
                .price
                .as_ref()
                .and_then(|price| rates?.convert(price, currency));
            PricedListing { listing, price }
        })
        .collect();
    listings.sort_by(|a, b| {
        let key = |p: &PricedListing| p.price.unwrap_or(f64::INFINITY);
        key(a).total_cmp(&key(b))
    });
    ListedReport {
        query_id: found.query_id,
        currency,
        total: found.total,
        listings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade::test_listing::listing;
    use crate::trade::{Price, Sort};

    fn priced(id: &str, exalted: Option<f64>) -> Listing {
        Listing {
            price: exalted.map(|amount| Price {
                amount,
                currency: "exalted".to_owned(),
            }),
            ..listing(id)
        }
    }

    fn order(listings: Vec<Listing>) -> Vec<Option<f64>> {
        let rates =
            Rates::from_ninja_json(r#"{"lines":[{"id":"exalted","primaryValue":0.01}]}"#).unwrap();
        let found = SearchOutcome {
            listings,
            query_id: "q".to_owned(),
            total: 2,
            sort: Sort::Price,
            skipped_mods: Vec::new(),
            wait_secs: None,
        };
        let report = listed_report(found, Some(&rates), Currency::Exalted);
        report.listings.iter().map(|p| p.price).collect()
    }

    #[test]
    fn listings_at_9_4_and_5_9_exalted_come_back_5_9_first() {
        let read = order(vec![priced("a", Some(9.4)), priced("b", Some(5.9))]);

        assert_eq!(read, [Some(5.9), Some(9.4)]);
    }

    #[test]
    fn a_listing_without_a_price_goes_last() {
        let read = order(vec![priced("a", None), priced("b", Some(2.0))]);

        assert_eq!(read, [Some(2.0), None]);
    }
}
