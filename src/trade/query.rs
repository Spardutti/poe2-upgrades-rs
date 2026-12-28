use super::avoid::avoid_group;
use super::base_mode::defence_filters;
use super::category::trade_category;
use super::move_speed::speed_group;
use super::price_cap::price_filter;
use super::search_mods::weighed_mods;
use super::spirit_filter::spirit_group;
use super::stat_groups::{count_group, must_have_groups, required_groups, weight_group};
use super::target_mods::TargetMods;
use super::{BaseMode, ModWeights, SearchRequest, StatIndex, TradeError};
use crate::pob::{Rarity, SlotItem};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Currency {
    Exalted,
    Divine,
    Chaos,
}

/// The most the user will pay, in one currency.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Budget {
    pub max: f64,
    pub currency: Currency,
}

/// Who may sell: instant buyout only, or instant buyout plus in-person sellers who are online.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sellers {
    InstantBuyout,
    All,
}

impl Sellers {
    fn status_option(self) -> &'static str {
        match self {
            Self::InstantBuyout => "securable",
            Self::All => "available",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Likeness,
    Price,
}

#[derive(Debug)]
pub(crate) struct Query {
    pub body: Value,
    pub skipped: Vec<String>,
}

/// A rare's mods as a weight group (Likeness) or a 2+ count group (Price), plus a group per required mod;
/// a unique by name, cheapest first.
pub(crate) fn build_query(
    request: &SearchRequest,
    stats: &StatIndex,
    sort: Sort,
) -> Result<Query, TradeError> {
    let ranking = match sort {
        Sort::Likeness => Ranking::Likeness(&request.weights),
        Sort::Price => Ranking::Price,
    };
    query_for(request, stats, &ranking)
}

/// A Likeness query that weighs each target mod 1/value and adds no rollable lines.
pub(crate) fn build_plain_query(
    request: &SearchRequest,
    stats: &StatIndex,
) -> Result<Query, TradeError> {
    query_for(request, stats, &Ranking::Likeness(&ModWeights::default()))
}

#[derive(Debug)]
enum Ranking<'a> {
    Likeness(&'a ModWeights),
    Price,
}

fn query_for(
    request: &SearchRequest,
    stats: &StatIndex,
    ranking: &Ranking<'_>,
) -> Result<Query, TradeError> {
    let target = &request.target;
    let category = trade_category(&target.item_type)
        .ok_or_else(|| TradeError::UnknownItemType(target.item_type.clone()))?;
    let mut query = json!({
        "status": { "option": request.sellers.status_option() },
        "filters": filters(category, request),
    });
    if target.rarity == Rarity::Unique {
        let speed = request.min_move_speed.map(speed_group);
        return Ok(unique_query(query, target, speed));
    }
    if request.base == BaseMode::Exact {
        query["type"] = json!(target.base);
    }
    let no_rollable = ModWeights::default();
    let weights = match ranking {
        Ranking::Likeness(weights) => weights,
        Ranking::Price => &no_rollable,
    };
    let mut mods = weighed_mods(request, stats, weights);
    if mods.mods.is_empty() && matches!(ranking, Ranking::Price) {
        mods = weighed_mods(request, stats, &request.weights);
    }
    if mods.mods.is_empty() {
        return Err(TradeError::NoSearchableMods);
    }
    let (mut groups, order) = rare_stats(&mods, request, ranking);
    let (must, missing) = must_carry_groups(request, stats);
    groups.extend(must);
    groups.extend(request.resist_needs.group());
    query["stats"] = json!(groups);
    Ok(Query {
        body: json!({ "query": query, "sort": order }),
        skipped: mods.skipped.into_iter().chain(missing).collect(),
    })
}

/// The must-have groups, the min spirit group, then the avoid group; lines the site lacks come back.
fn must_carry_groups(request: &SearchRequest, stats: &StatIndex) -> (Vec<Value>, Vec<String>) {
    let (mut groups, mut missing) = must_have_groups(&request.must_have, stats);
    let (avoid, unknown) = avoid_group(&request.avoid, stats);
    if let Some(min) = request.min_spirit {
        match spirit_group(min, stats) {
            Some(group) => groups.push(group),
            None => missing.push("+# to Spirit".to_owned()),
        }
    }
    groups.extend(avoid);
    missing.extend(unknown);
    (groups, missing)
}

fn rare_stats(
    mods: &TargetMods,
    request: &SearchRequest,
    ranking: &Ranking<'_>,
) -> (Vec<Value>, Value) {
    let (group, order) = match ranking {
        Ranking::Likeness(weights) => (
            weight_group(mods, weights),
            json!({ "statgroup.0": "desc" }),
        ),
        Ranking::Price => (count_group(mods), json!({ "price": "asc" })),
    };
    let groups = std::iter::once(group)
        .chain(required_groups(mods))
        .chain(request.min_move_speed.map(speed_group))
        .collect();
    (groups, order)
}

/// A unique searched by its name and base, cheapest first.
fn unique_query(mut query: Value, target: &SlotItem, speed: Option<Value>) -> Query {
    query["name"] = json!(target.name);
    query["type"] = json!(target.base);
    if let Some(group) = speed {
        query["stats"] = json!([group]);
    }
    Query {
        body: json!({ "query": query, "sort": { "price": "asc" } }),
        skipped: Vec::new(),
    }
}

fn filters(category: &str, request: &SearchRequest) -> Value {
    let mut filters = json!({
        "type_filters": { "filters": { "category": { "option": category } } }
    });
    if let Some(cap) = request.budget {
        filters["trade_filters"] = json!({ "filters": { "price": price_filter(cap) } });
    }
    if let Some(max_level) = request.max_level {
        filters["req_filters"] = json!({ "filters": { "lvl": { "max": max_level } } });
    }
    if request.base == BaseMode::Similar
        && request.target.rarity != Rarity::Unique
        && let Some(defences) = request.target.sub_type.as_deref().and_then(defence_filters)
    {
        filters["equipment_filters"] = json!({ "filters": defences });
    }
    filters
}

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;
