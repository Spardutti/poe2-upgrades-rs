use super::{TradeClient, TradeError};
use serde::Deserialize;
use std::collections::HashMap;

const CDN: &str = "https://web.poecdn.com";

#[derive(Debug, Deserialize)]
struct StaticReply {
    result: Vec<Group>,
}

#[derive(Debug, Deserialize)]
struct Group {
    entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    image: Option<String>,
}

impl TradeClient {
    /// Currency id, like "divine", to its picture's URL on the trade site's CDN.
    pub fn currency_icons(&self) -> Result<HashMap<String, String>, TradeError> {
        parse_currency_icons(&self.get_ok("/api/trade2/data/static")?)
    }
}

fn parse_currency_icons(json: &str) -> Result<HashMap<String, String>, TradeError> {
    let reply: StaticReply = serde_json::from_str(json)?;
    Ok(reply
        .result
        .into_iter()
        .flat_map(|group| group.entries)
        .filter_map(|entry| Some((entry.id, format!("{CDN}{}", entry.image?))))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATIC: &str = r#"{"result":[{"id":"Currency","label":"Currency","entries":[{"id":"divine","text":"Divine Orb","image":"/gen/image/x/Divine.png"},{"id":"sep","text":""}]}]}"#;

    #[test]
    fn divine_maps_to_its_poecdn_picture() {
        let icons = parse_currency_icons(STATIC).unwrap();

        assert_eq!(
            icons.get("divine").map(String::as_str),
            Some("https://web.poecdn.com/gen/image/x/Divine.png")
        );
    }

    #[test]
    fn an_entry_without_an_image_is_left_out() {
        let icons = parse_currency_icons(STATIC).unwrap();

        assert_eq!(icons.len(), 1);
    }
}
