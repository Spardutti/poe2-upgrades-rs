use super::{Budget, Currency, Price, TradeError};
use serde::Deserialize;
use std::collections::HashMap;

/// poe.ninja's value of each currency in divines, keyed by the trade site's currency id.
#[derive(Debug)]
pub struct Rates {
    in_divines: HashMap<String, f64>,
}

#[derive(Debug, Deserialize)]
struct NinjaReply {
    lines: Vec<Line>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    id: String,
    primary_value: f64,
}

impl Rates {
    /// Reads poe.ninja's /poe2/api/economy/exchange/current/overview?type=Currency reply.
    pub fn from_ninja_json(json: &str) -> Result<Self, TradeError> {
        let reply: NinjaReply = serde_json::from_str(json)?;
        let mut in_divines: HashMap<String, f64> = reply
            .lines
            .into_iter()
            .filter(|line| line.primary_value > 0.0)
            .map(|line| (line.id, line.primary_value))
            .collect();
        in_divines.insert("divine".to_owned(), 1.0);
        Ok(Self { in_divines })
    }

    /// None when either currency has no known rate.
    pub fn convert(&self, price: &Price, to: Currency) -> Option<f64> {
        let from = self.in_divines.get(&price.currency)?;
        let to = self.in_divines.get(currency_id(to))?;
        Some(price.amount * from / to)
    }

    pub fn divines(&self, budget: Budget) -> Option<f64> {
        let price = Price {
            amount: budget.max,
            currency: currency_id(budget.currency).to_owned(),
        };
        self.convert(&price, Currency::Divine)
    }
}

pub(super) fn currency_id(currency: Currency) -> &'static str {
    match currency {
        Currency::Exalted => "exalted",
        Currency::Divine => "divine",
        Currency::Chaos => "chaos",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../tests/fixtures/ninja_currency.json");

    fn price(amount: f64, currency: &str) -> Price {
        Price {
            amount,
            currency: currency.to_owned(),
        }
    }

    fn rates(lines: &str) -> Rates {
        Rates::from_ninja_json(&format!(r#"{{"lines":[{lines}]}}"#)).unwrap()
    }

    #[test]
    fn one_divine_is_92_89_exalted_when_exalted_is_0_010765_divine() {
        let rates = rates(r#"{"id":"exalted","primaryValue":0.010765}"#);

        let exalted = rates
            .convert(&price(1.0, "divine"), Currency::Exalted)
            .unwrap();

        assert!((exalted - 92.89).abs() < 0.01, "got {exalted}");
    }

    #[test]
    fn ten_alch_at_0_01062_divine_is_about_9_86_exalted() {
        let rates = rates(
            r#"{"id":"alch","primaryValue":0.01062},{"id":"exalted","primaryValue":0.01077}"#,
        );

        let exalted = rates
            .convert(&price(10.0, "alch"), Currency::Exalted)
            .unwrap();

        assert!((exalted - 9.861).abs() < 0.01, "got {exalted}");
    }

    #[test]
    fn unknown_currency_mirror_shard_converts_to_none() {
        let rates = rates(r#"{"id":"exalted","primaryValue":0.01077}"#);

        assert_eq!(
            rates.convert(&price(1.0, "mirror-shard"), Currency::Exalted),
            None
        );
    }

    #[test]
    fn a_budget_of_186_exalted_is_about_2_divines() {
        let rates = rates(r#"{"id":"exalted","primaryValue":0.010765}"#);
        let budget = Budget {
            max: 186.0,
            currency: Currency::Exalted,
        };

        let divines = rates.divines(budget).unwrap();

        assert!((divines - 2.0023).abs() < 0.001, "got {divines}");
    }

    #[test]
    fn a_currency_worth_0_is_unknown() {
        let rates =
            rates(r#"{"id":"exalted","primaryValue":0.01},{"id":"scrap","primaryValue":0}"#);

        assert_eq!(rates.convert(&price(1.0, "scrap"), Currency::Exalted), None);
    }

    #[test]
    fn fixture_ninja_reply_puts_1_chaos_at_about_4_5_exalted() {
        let rates = Rates::from_ninja_json(FIXTURE).unwrap();

        let exalted = rates
            .convert(&price(1.0, "chaos"), Currency::Exalted)
            .unwrap();

        assert!((exalted - 4.518).abs() < 0.01, "got {exalted}");
    }
}
