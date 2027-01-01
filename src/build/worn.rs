use super::build_tag::{tag_attribute, tags};
use super::{BuildError, BuildXml, ItemText};

/// The build wearing item in slot of its active item set; everything else in the file stays as it was.
pub fn with_item(xml: BuildXml, slot: &str, item: &ItemText) -> Result<BuildXml, BuildError> {
    let missing = || BuildError::NoSlot(slot.to_owned());
    let text = xml.as_str();
    let (items_at, items_tag) = *tags(text, "Items").first().ok_or_else(missing)?;
    let (slot_at, slot_tag) = active_slot(text, items_tag, slot).ok_or_else(missing)?;
    let id = next_item_id(text);
    let list_at = items_at + items_tag.len() + 1;
    let text = [
        &text[..list_at],
        &format!("\n<Item id=\"{id}\">\n{}\n</Item>", escaped(item.as_str())),
        &text[list_at..slot_at],
        &pointed_at(slot_tag, id),
        &text[slot_at + slot_tag.len()..],
    ]
    .concat();
    Ok(BuildXml { text, ..xml })
}

/// None for a jewel socket: its jewel is saved with the passive tree, not here.
fn active_slot<'a>(text: &'a str, items_tag: &str, slot: &str) -> Option<(usize, &'a str)> {
    if slot.starts_with("Jewel ") {
        return None;
    }
    let sets = tags(text, "ItemSet");
    let active = tag_attribute(items_tag, "activeItemSet");
    let (start, _) = *sets
        .iter()
        .find(|(_, tag)| tag_attribute(tag, "id") == active)
        .or(sets.first())?;
    let end = start + text[start..].find("</ItemSet>")?;
    tags(text, "Slot")
        .into_iter()
        .find(|(at, tag)| (start..end).contains(at) && tag_attribute(tag, "name") == Some(slot))
}

fn next_item_id(text: &str) -> u32 {
    let ids = tags(text, "Item")
        .into_iter()
        .filter_map(|(_, tag)| tag_attribute(tag, "id")?.parse::<u32>().ok());
    ids.max().unwrap_or(0) + 1
}

fn pointed_at(slot_tag: &str, id: u32) -> String {
    match tag_attribute(slot_tag, "itemId") {
        Some(old) => {
            slot_tag.replacen(&format!("itemId=\"{old}\""), &format!("itemId=\"{id}\""), 1)
        }
        None => slot_tag.replacen("<Slot", &format!("<Slot itemId=\"{id}\""), 1),
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
#[path = "worn_tests.rs"]
mod tests;
