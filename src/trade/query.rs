use super::base_mode::defence_filters;
use super::category::trade_category;
use super::move_speed::speed_group;
use super::price_cap::price_filter;
use super::search_mods::search_mods;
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
    let weights = match sort {
        Sort::Likeness => &request.weights,
        Sort::Price => &no_rollable,
    };
    let mods = search_mods(target, stats, weights);
    if mods.mods.is_empty() {
        return Err(TradeError::NoSearchableMods);
    }
    let (groups, order) = rare_stats(&mods, request, sort);
    query["stats"] = json!(groups);
    Ok(Query {
        body: json!({ "query": query, "sort": order }),
        skipped: mods.skipped,
    })
}

fn rare_stats(mods: &TargetMods, request: &SearchRequest, sort: Sort) -> (Vec<Value>, Value) {
    let (group, order) = match sort {
        Sort::Likeness => (
            weight_group(mods, &request.weights),
            json!({ "statgroup.0": "desc" }),
        ),
        Sort::Price => (count_group(mods), json!({ "price": "asc" })),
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

/// Each mod weighs what PoB says a point is worth, else 1/target value so a match on it scores 1.
fn weight_group(mods: &TargetMods, weights: &ModWeights) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| {
            let weight = weights
                .per_point(&m.line)
                .unwrap_or_else(|| m.value.map_or(1.0, |value| 1.0 / value));
            m.ids
                .iter()
                .map(move |id| json!({ "id": id, "value": { "weight": weight } }))
        })
        .collect();
    json!({ "type": "weight", "filters": filters })
}

fn count_group(mods: &TargetMods) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| m.ids.iter())
        .map(|id| json!({ "id": id }))
        .collect();
    json!({ "type": "count", "value": { "min": mods.mods.len().min(2) }, "filters": filters })
}

/// One group per required mod, so a listing must carry it (any of its ids) to show.
fn required_groups(mods: &TargetMods) -> impl Iterator<Item = Value> + '_ {
    mods.mods.iter().filter(|m| m.required).map(|m| {
        let filters: Vec<Value> = m.ids.iter().map(|id| json!({ "id": id })).collect();
        json!({ "type": "count", "value": { "min": 1 }, "filters": filters })
    })
}

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;
