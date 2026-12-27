use super::TradeError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Price {
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listing {
    pub id: String,
    /// The search that found it; travel to the hideout needs it.
    pub query_id: String,
    pub rarity: String,
    pub name: String,
    pub base: String,
    /// The item's own stat lines, like "Energy Shield: 47".
    pub properties: Vec<String>,
    pub enchants: Vec<String>,
    pub runes: Vec<String>,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
    pub price: Option<Price>,
    pub seller: String,
    pub hideout_token: Option<String>,
    /// The trade site's picture, on web.poecdn.com.
    pub icon: Option<String>,
    pub item_level: Option<u32>,
    pub required_level: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct FetchReply {
    result: Vec<Option<Entry>>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    listing: ListingInfo,
    item: Item,
}

#[derive(Debug, Deserialize)]
struct ListingInfo {
    price: Option<Price>,
    account: Account,
    #[serde(default)]
    hideout_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Account {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    rarity: String,
    name: String,
    type_line: String,
    base_type: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    ilvl: Option<u32>,
    #[serde(default)]
    requirements: Vec<Property>,
    #[serde(default)]
    properties: Vec<Property>,
    #[serde(default)]
    granted_skills: Vec<Property>,
    #[serde(default)]
    enchant_mods: Vec<Mod>,
    #[serde(default)]
    rune_mods: Vec<Mod>,
    #[serde(default)]
    implicit_mods: Vec<Mod>,
    #[serde(default)]
    explicit_mods: Vec<Mod>,
    #[serde(default)]
    fractured_mods: Vec<Mod>,
    #[serde(default)]
    desecrated_mods: Vec<Mod>,
}

#[derive(Debug, Deserialize)]
struct Mod {
    description: String,
}

/// A stat line: its name, then each value as text and a display style the app ignores.
#[derive(Debug, Deserialize)]
struct Property {
    name: String,
    #[serde(default)]
    values: Vec<(String, serde::de::IgnoredAny)>,
}

/// Reads a /api/trade2/fetch reply in its order; null entries (sold since the search) are dropped.
pub(crate) fn parse_fetch(json: &str) -> Result<Vec<Listing>, TradeError> {
    let reply: FetchReply = serde_json::from_str(json)?;
    Ok(reply.result.into_iter().flatten().map(listing).collect())
}

fn listing(entry: Entry) -> Listing {
    let item = entry.item;
    let lines = |mods: Vec<Mod>| mods.iter().map(|m| plain_text(&m.description)).collect();
    Listing {
        id: entry.id,
        query_id: String::new(),
        rarity: item.rarity,
        enchants: lines(item.enchant_mods),
        runes: lines(item.rune_mods),
        name: if item.name.is_empty() {
            item.type_line
        } else {
            item.name
        },
        base: item.base_type,
        properties: item
            .properties
            .iter()
            .chain(&item.granted_skills)
            .filter_map(property_line)
            .collect(),
        implicits: lines(item.implicit_mods),
        explicits: lines(
            [
                item.fractured_mods,
                item.explicit_mods,
                item.desecrated_mods,
            ]
            .into_iter()
            .flatten()
            .collect(),
        ),
        price: entry.listing.price,
        seller: entry.listing.account.name,
        hideout_token: entry.listing.hideout_token,
        required_level: required_level(&item.requirements),
        icon: item.icon,
        item_level: item.ilvl,
    }
}

fn required_level(requirements: &[Property]) -> Option<u32> {
    let level = requirements
        .iter()
        .find(|line| plain_text(&line.name) == "Level")?;
    level.values.first()?.0.parse().ok()
}

/// "Energy Shield: 47", or the name with {0} filled in; None when the line has no value.
fn property_line(property: &Property) -> Option<String> {
    let values: Vec<String> = property
        .values
        .iter()
        .map(|(value, _)| plain_text(value))
        .collect();
    if values.is_empty() {
        return None;
    }
    let name = plain_text(&property.name);
    if !name.contains("{0}") {
        return Some(format!("{name}: {}", values.join(", ")));
    }
    let filled = values.iter().enumerate().fold(name, |line, (at, value)| {
        line.replace(&format!("{{{at}}}"), value)
    });
    Some(filled)
}

/// "+22% to [Resistances|Lightning Resistance]" -> "+22% to Lightning Resistance".
fn plain_text(description: &str) -> String {
    let mut out = String::with_capacity(description.len());
    let mut rest = description;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|at| open + at) else {
            break;
        };
        out.push_str(&rest[..open]);
        let tag = &rest[open + 1..close];
        out.push_str(tag.rsplit_once('|').map_or(tag, |(_, shown)| shown));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
