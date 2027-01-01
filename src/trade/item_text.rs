use super::Listing;

const SEPARATOR: &str = "--------";

/// The listing as the game copies it with Ctrl+C, with your runes when they are counted, so PoB can score it.
pub(crate) fn listing_item_text(listing: &Listing) -> String {
    item_text(listing, listing.counted_runes())
}

/// Like listing_item_text, with the listing's own runes: the item as the buyer gets it.
pub(crate) fn own_item_text(listing: &Listing) -> String {
    item_text(listing, &listing.runes)
}

fn item_text(listing: &Listing, runes: &[String]) -> String {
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
mod tests {
    use super::*;
    use crate::trade::test_listing::listing;

    fn dusk_finger() -> Listing {
        Listing {
            implicits: vec!["+22% to Lightning Resistance".to_owned()],
            explicits: vec!["+118 to maximum Life".to_owned()],
            ..listing("a")
        }
    }

    #[test]
    fn rare_dusk_finger_reads_rarity_name_base_then_mods() {
        assert_eq!(
            listing_item_text(&dusk_finger()),
            "Rarity: Rare\nDusk Finger\nTopaz Ring\n--------\n+22% to Lightning Resistance (implicit)\n--------\n+118 to maximum Life"
        );
    }

    #[test]
    fn magic_item_has_its_full_name_on_one_line() {
        let magic = Listing {
            rarity: "Magic".to_owned(),
            name: "Azure Amulet of the Cloud".to_owned(),
            base: "Azure Amulet".to_owned(),
            ..listing("a")
        };

        assert_eq!(
            listing_item_text(&magic),
            "Rarity: Magic\nAzure Amulet of the Cloud"
        );
    }

    #[test]
    fn item_without_implicits_has_one_separator() {
        let plain = Listing {
            implicits: Vec::new(),
            ..dusk_finger()
        };

        assert_eq!(
            listing_item_text(&plain),
            "Rarity: Rare\nDusk Finger\nTopaz Ring\n--------\n+118 to maximum Life"
        );
    }

    #[test]
    fn two_sockets_are_named_so_pob_does_not_raise_the_shown_rune_values_again() {
        let socketed = Listing {
            sockets: 2,
            explicits: Vec::new(),
            implicits: Vec::new(),
            ..listing("a")
        };

        assert!(listing_item_text(&socketed).ends_with("Topaz Ring\n--------\nSockets: S S "));
    }

    #[test]
    fn rune_lines_are_marked_rune() {
        let runed = Listing {
            runes: vec!["+10% to Fire Resistance".to_owned()],
            implicits: Vec::new(),
            explicits: Vec::new(),
            ..listing("a")
        };

        assert!(listing_item_text(&runed).ends_with("--------\n+10% to Fire Resistance (rune)"));
    }

    #[test]
    fn r7_a_listing_with_quality_20_reads_quality_plus_20_percent() {
        let boots = Listing {
            properties: vec!["Energy Shield: 259".to_owned(), "Quality: +20%".to_owned()],
            implicits: Vec::new(),
            ..dusk_finger()
        };

        assert_eq!(
            listing_item_text(&boots),
            "Rarity: Rare\nDusk Finger\nTopaz Ring\n--------\nQuality: +20%\n--------\n+118 to maximum Life"
        );
    }

    #[test]
    fn a_catalyst_quality_is_left_out() {
        let ring = Listing {
            properties: vec!["Quality (Caster Modifiers): +20%".to_owned()],
            ..dusk_finger()
        };

        assert_eq!(listing_item_text(&ring), listing_item_text(&dusk_finger()));
    }

    #[test]
    fn item_level_80_has_its_own_line() {
        let ring = Listing {
            item_level: Some(80),
            implicits: Vec::new(),
            ..dusk_finger()
        };

        assert_eq!(
            listing_item_text(&ring),
            "Rarity: Rare\nDusk Finger\nTopaz Ring\n--------\nItem Level: 80\n--------\n+118 to maximum Life"
        );
    }

    #[test]
    fn r4_own_item_text_keeps_the_listings_rune_when_yours_is_counted() {
        let runed = Listing {
            runes: vec!["+10% to Fire Resistance".to_owned()],
            your_runes: Some(vec!["+18% to Cold Resistance".to_owned()]),
            implicits: Vec::new(),
            explicits: Vec::new(),
            ..listing("a")
        };

        assert!(own_item_text(&runed).ends_with("--------\n+10% to Fire Resistance (rune)"));
        assert!(listing_item_text(&runed).ends_with("--------\n+18% to Cold Resistance (rune)"));
    }
}
