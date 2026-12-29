use super::Listing;

const SEPARATOR: &str = "--------";

/// The listing as the game copies it with Ctrl+C, so PoB can read it.
pub(crate) fn listing_item_text(listing: &Listing) -> String {
    let mut lines = vec![format!("Rarity: {}", listing.rarity), listing.name.clone()];
    if listing.name != listing.base && matches!(listing.rarity.as_str(), "Rare" | "Unique") {
        lines.push(listing.base.clone());
    }
    if listing.sockets > 0 {
        lines.push(SEPARATOR.to_owned());
        lines.push(format!("Sockets: {}", "S ".repeat(listing.sockets)));
    }
    let sections = [
        (&listing.enchants, " (enchant)"),
        (listing.counted_runes(), " (rune)"),
        (&listing.implicits, " (implicit)"),
        (&listing.explicits, ""),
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
}
