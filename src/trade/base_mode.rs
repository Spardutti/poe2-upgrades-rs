use serde::Deserialize;
use serde_json::{Map, Value, json};

/// Which bases a search may return: the target's own, any with the same defences, or any at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseMode {
    Exact,
    Similar,
    Any,
}

const DEFENCES: [(&str, &str); 3] = [("Armour", "ar"), ("Evasion", "ev"), ("Energy Shield", "es")];

/// Trade equipment filters for bases with exactly the defences named in a PoB subtype like "Armour/Evasion".
pub(crate) fn defence_filters(sub_type: &str) -> Option<Value> {
    let named: Vec<&str> = sub_type.split('/').collect();
    if !named.iter().all(|word| DEFENCES.iter().any(|(name, _)| name == word)) {
        return None;
    }
    let filters: Map<String, Value> = DEFENCES
        .iter()
        .map(|(name, id)| {
            let range = if named.contains(name) { json!({ "min": 1 }) } else { json!({ "max": 0 }) };
            ((*id).to_owned(), range)
        })
        .collect();
    Some(Value::Object(filters))
}

#[cfg(test)]
#[path = "base_mode_tests.rs"]
mod tests;
