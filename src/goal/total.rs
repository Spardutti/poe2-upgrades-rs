use crate::pob::{GearSlot, SlotItem};
use crate::trade::{template, trade_line};

/// Jewels, flasks, charms and the swap weapons stay out of a goal's total.
const COUNTED_SLOTS: [&str; 10] = [
    "Weapon 1",
    "Weapon 2",
    "Helmet",
    "Body Armour",
    "Gloves",
    "Boots",
    "Amulet",
    "Ring 1",
    "Ring 2",
    "Belt",
];

/// The sum of every line that reads as wanted, like "#% increased Rarity of Items found".
pub fn line_total<'a>(lines: impl IntoIterator<Item = &'a String>, wanted: &str) -> f64 {
    lines
        .into_iter()
        .filter(|line| template(line) == wanted)
        .filter_map(|line| first_number(line))
        .sum()
}

/// What the gear you keep already adds: armour, jewellery and main weapons outside changed.
pub fn worn_total(gear: &[GearSlot], changed: &[String], wanted: &str) -> f64 {
    gear.iter()
        .filter(|worn| COUNTED_SLOTS.contains(&worn.slot.as_str()) && !changed.contains(&worn.slot))
        .filter_map(|worn| worn.item.as_ref())
        .map(|item| item_total(item, wanted))
        .sum()
}

/// Your item's lines in the trade site's words, which is how wanted is written.
pub(super) fn item_total(item: &SlotItem, wanted: &str) -> f64 {
    let lines: Vec<String> = item
        .enchants
        .iter()
        .chain(&item.runes)
        .chain(&item.implicits)
        .chain(&item.explicits)
        .map(|line| trade_line(&item.item_type, line).into_owned())
        .collect();
    line_total(&lines, wanted)
}

fn first_number(line: &str) -> Option<f64> {
    let start = line.find(|c: char| c.is_ascii_digit())?;
    let digits = &line[start..];
    let end = digits
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(digits.len());
    let number: f64 = digits[..end].parse().ok()?;
    Some(if line[..start].ends_with('-') {
        -number
    } else {
        number
    })
}

#[cfg(test)]
#[path = "total_tests.rs"]
mod tests;
