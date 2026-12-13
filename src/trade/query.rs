use super::category::trade_category;
use super::move_speed::{speed_group, speed_line};
use super::target_mods::{TargetMods, read_target_mods};
use super::{SearchRequest, StatIndex, TradeError};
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

/// The most the user will pay; the trade site converts other currencies itself.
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
    let speed = speed_groups(request, stats);
    if target.rarity == Rarity::Unique {
        return Ok(unique_query(query, target, speed));
    }
    if request.same_base {
        query["type"] = json!(target.base);
    }
    let mut mods = read_target_mods(target, stats);
    if mods.mods.is_empty() {
        return Err(TradeError::NoSearchableMods);
    }
    let (group, order) = match sort {
        Sort::Likeness => (weight_group(&mods), json!({ "statgroup.0": "desc" })),
        Sort::Price => (count_group(&mods), json!({ "price": "asc" })),
    };
    let groups: Vec<Value> = std::iter::once(group)
        .chain(required_groups(&mods))
        .chain(speed.groups)
        .collect();
    query["stats"] = json!(groups);
    mods.skipped.extend(speed.skipped);
    Ok(Query {
        body: json!({ "query": query, "sort": order }),
        skipped: mods.skipped,
    })
}

/// A unique searched by its name and base, cheapest first.
fn unique_query(mut query: Value, target: &SlotItem, speed: SpeedGroups) -> Query {
    query["name"] = json!(target.name);
    query["type"] = json!(target.base);
    if !speed.groups.is_empty() {
        query["stats"] = json!(speed.groups);
    }
    Query {
        body: json!({ "query": query, "sort": { "price": "asc" } }),
        skipped: speed.skipped,
    }
}

struct SpeedGroups {
    groups: Vec<Value>,
    skipped: Vec<String>,
}

/// The minimum speed group when asked for; a speed the site cannot search for is skipped.
fn speed_groups(request: &SearchRequest, stats: &StatIndex) -> SpeedGroups {
    let mut speed = SpeedGroups {
        groups: Vec::new(),
        skipped: Vec::new(),
    };
    let Some(min) = request.min_move_speed else {
        return speed;
    };
    match speed_group(stats, min) {
        Some(group) => speed.groups.push(group),
        None => speed.skipped.push(speed_line(min)),
    }
    speed
}

fn filters(category: &str, request: &SearchRequest) -> Value {
    let mut filters = json!({
        "type_filters": { "filters": { "category": { "option": category } } }
    });
    if let Some(budget) = request.budget {
        filters["trade_filters"] = json!({
            "filters": { "price": { "max": budget.max, "option": budget.currency } }
        });
    }
    if let Some(max_level) = request.max_level {
        filters["req_filters"] = json!({ "filters": { "lvl": { "max": max_level } } });
    }
    filters
}

/// Each mod weighs 1/target value, so a listing that matches the target on a mod scores 1 for it.
fn weight_group(mods: &TargetMods) -> Value {
    let filters: Vec<Value> = mods
        .mods
        .iter()
        .flat_map(|m| {
            let weight = m.value.map_or(1.0, |value| 1.0 / value);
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
