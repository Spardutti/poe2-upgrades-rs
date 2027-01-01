use super::Listing;

const SEPARATOR: &str = "--------";

/// The listing as the game copies it with Ctrl+C, with your runes when they are counted, so PoB can score it.
pub(crate) fn listing_item_text(listing: &Listing) -> String {
    item_text(listing, listing.counted_runes(), &[])
}

/// Like listing_item_text, with the listing's own runes and the skills it grants: the item as the buyer gets it.
pub(crate) fn own_item_text(listing: &Listing) -> String {
    let skills: Vec<&str> = listing
        .properties
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("Grants Skill: "))
        .collect();
    item_text(listing, &listing.runes, &skills)
}

fn item_text(listing: &Listing, runes: &[String], skills: &[&str]) -> String {
    let mut lines = vec![format!("Rarity: {}", listing.rarity), listing.name.clone()];
    if listing.name != listing.base && matches!(listing.rarity.as_str(), "Rare" | "Unique") {
        lines.push(listing.base.clone());
    }
    if let Some(quality) = quality_line(listing) {
        lines.extend([SEPARATOR.to_owned(), quality.clone()]);
    }
    if listing.sockets > 0 {
        lines.push(SEPARATOR.to_owned());
        lines.push(format!("Sockets: {}", "S ".repeat(listing.sockets)));
    }
    if let Some(level) = listing.item_level {
        lines.extend([SEPARATOR.to_owned(), format!("Item Level: {level}")]);
    }
    if !skills.is_empty() {
        lines.push(SEPARATOR.to_owned());
        lines.extend(skills.iter().map(|skill| (*skill).to_owned()));
    }
    let sections = [
        (listing.enchants.as_slice(), " (enchant)"),
        (runes, " (rune)"),
        (listing.implicits.as_slice(), " (implicit)"),
        (listing.explicits.as_slice(), ""),
    ];
    for (mods, mark) in sections {
        if mods.is_empty() {
            continue;
        }
        lines.push(SEPARATOR.to_owned());
        lines.extend(mods.iter().map(|line| format!("{line}{mark}")));
    }
    lines.join("\n")
}

/// Plain quality only: a catalyst's "Quality (Caster Modifiers)" may already be in the mod values shown.
fn quality_line(listing: &Listing) -> Option<&String> {
    listing
        .properties
        .iter()
        .find(|line| line.starts_with("Quality: "))
}

#[cfg(test)]
#[path = "item_text_tests.rs"]
mod tests;
