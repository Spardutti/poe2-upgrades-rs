use super::{TradeApi, TradeError};
use serde_json::json;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

const ICON_HOST: &str = "https://web.poecdn.com/";

/// What to find a picture for when no listing gave one: a unique by name, else a base type.
#[derive(Debug)]
pub struct IconQuery {
    pub league: String,
    pub name: String,
    pub base: String,
    pub unique: bool,
}

/// The cached picture's path for key (a CDN URL or a name); the file may not exist yet.
pub fn icon_path(folder: &Path, key: &str) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    folder.join(format!("{:016x}.png", hasher.finish()))
}

/// The icon URL of the first listing for query; None when the site lists none.
pub fn find_icon_url(api: &impl TradeApi, query: &IconQuery) -> Result<Option<String>, TradeError> {
    let found = api.search(&query.league, &icon_search_body(query))?;
    let Some(first) = found.ids.first() else {
        return Ok(None);
    };
    let listings = api.fetch(std::slice::from_ref(first), &found.query_id)?;
    Ok(listings.into_iter().find_map(|listing| listing.icon))
}

pub(crate) fn check_icon_url(url: &str) -> Result<(), TradeError> {
    if url.starts_with(ICON_HOST) {
        Ok(())
    } else {
        Err(TradeError::IconHost)
    }
}

fn icon_search_body(query: &IconQuery) -> serde_json::Value {
    let mut search = json!({ "status": { "option": "available" }, "type": query.base });
    if query.unique {
        search["name"] = json!(query.name);
    }
    json!({ "query": search })
}

#[cfg(test)]
#[path = "icon_tests.rs"]
mod tests;
