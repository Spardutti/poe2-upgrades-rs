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
    pub rarity: String,
    pub name: String,
    pub base: String,
    pub enchants: Vec<String>,
    pub runes: Vec<String>,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
    pub price: Option<Price>,
    pub seller: String,
    pub hideout_token: Option<String>,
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
    enchant_mods: Vec<Mod>,
    #[serde(default)]
    rune_mods: Vec<Mod>,
    #[serde(default)]
    implicit_mods: Vec<Mod>,
    #[serde(default)]
    explicit_mods: Vec<Mod>,
}

#[derive(Debug, Deserialize)]
struct Mod {
    description: String,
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
        rarity: item.rarity,
        enchants: lines(item.enchant_mods),
        runes: lines(item.rune_mods),
        name: if item.name.is_empty() {
            item.type_line
        } else {
            item.name
        },
        base: item.base_type,
        implicits: lines(item.implicit_mods),
        explicits: lines(item.explicit_mods),
        price: entry.listing.price,
        seller: entry.listing.account.name,
        hideout_token: entry.listing.hideout_token,
    }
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
