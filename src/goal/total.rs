use crate::pob::{GearSlot, SlotItem};
use crate::trade::template;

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
        .map(|item| line_total(item_lines(item), wanted))
        .sum()
}

pub(super) fn item_lines(item: &SlotItem) -> impl Iterator<Item = &String> {
    item.enchants
        .iter()
        .chain(&item.runes)
        .chain(&item.implicits)
        .chain(&item.explicits)
}

/// Fire, cold and lightning, from single, paired and all-resistance lines alike.
pub(super) fn resist_totals<'a>(lines: impl Iterator<Item = &'a String> + Clone) -> [f64; 3] {
    ["Fire", "Cold", "Lightning"].map(|element| {
        lines
            .clone()
            .filter(|line| resists(line, element))
            .filter_map(|line| first_number(line))
            .sum()
    })
}

fn resists(line: &str, element: &str) -> bool {
    let shape = template(line);
    let named = shape.strip_prefix("#% to ").and_then(|rest| {
        rest.strip_suffix(" Resistance")
            .or_else(|| rest.strip_suffix(" Resistances"))
    });
    named.is_some_and(|named| {
        named == "all Elemental" || named.split(" and ").any(|name| name == element)
    })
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
