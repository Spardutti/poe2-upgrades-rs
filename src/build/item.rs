use super::BuildError;

/// One item's text, as the game copies it with Ctrl+C.
#[derive(Debug, Clone)]
pub struct ItemText(String);

impl ItemText {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Trims pasted item text; PoB itself decides later whether it is a real item.
pub fn parse_item_text(text: &str) -> Result<ItemText, BuildError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(BuildError::EmptyItem);
    }
    Ok(ItemText(text.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_surrounding_whitespace_from_item_text() {
        let item = parse_item_text("  Rarity: Rare\nGale Loop\n").unwrap();

        assert_eq!(item.as_str(), "Rarity: Rare\nGale Loop");
    }

    #[test]
    fn rejects_blank_item_text_as_empty_item() {
        assert!(matches!(
            parse_item_text("  \n"),
            Err(BuildError::EmptyItem)
        ));
    }
}
