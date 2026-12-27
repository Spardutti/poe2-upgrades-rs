use super::build_tag::{tag_attribute, tags};
use super::{BuildError, BuildXml};

/// The build with nothing worn in slot; NoSlot when the build has no such gear slot, as for a jewel socket.
pub fn without_item(xml: BuildXml, slot: &str) -> Result<BuildXml, BuildError> {
    let worn: Vec<(usize, &str)> = tags(xml.as_str(), "Slot")
        .into_iter()
        .filter(|(_, tag)| tag_attribute(tag, "name") == Some(slot))
        .collect();
    if worn.is_empty() {
        return Err(BuildError::NoSlot(slot.to_owned()));
    }
    let mut text = String::with_capacity(xml.text.len());
    let mut copied = 0;
    for (at, tag) in worn {
        text.push_str(&xml.text[copied..at]);
        text.push_str(&emptied(tag));
        copied = at + tag.len();
    }
    text.push_str(&xml.text[copied..]);
    Ok(BuildXml { text, ..xml })
}

fn emptied(tag: &str) -> String {
    match tag_attribute(tag, "itemId") {
        Some(id) => tag.replacen(&format!("itemId=\"{id}\""), "itemId=\"0\"", 1),
        None => tag.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEAR: &str = r#"<Items><ItemSet id="1"><Slot itemId="14" itemPbURL="" name="Amulet"/><Slot name="Ring 1" itemId="9"/></ItemSet></Items>"#;

    fn emptied_text(text: &str, slot: &str) -> String {
        let xml = without_item(BuildXml::for_test(text), slot).unwrap();
        xml.as_str().to_owned()
    }

    #[test]
    fn emptying_the_amulet_sets_item_14_to_0_and_leaves_ring_1_with_item_9() {
        assert_eq!(
            emptied_text(GEAR, "Amulet"),
            GEAR.replace(r#"itemId="14""#, r#"itemId="0""#)
        );
    }

    #[test]
    fn emptying_ring_1_leaves_the_amulet_with_item_14() {
        assert_eq!(
            emptied_text(GEAR, "Ring 1"),
            GEAR.replace(r#"itemId="9""#, r#"itemId="0""#)
        );
    }

    #[test]
    fn two_item_sets_both_lose_their_amulet() {
        let two = r#"<ItemSet id="1"><Slot itemId="14" name="Amulet"/></ItemSet><ItemSet id="2"><Slot itemId="3" name="Amulet"/></ItemSet>"#;

        assert_eq!(
            emptied_text(two, "Amulet"),
            r#"<ItemSet id="1"><Slot itemId="0" name="Amulet"/></ItemSet><ItemSet id="2"><Slot itemId="0" name="Amulet"/></ItemSet>"#
        );
    }

    #[test]
    fn slot_jewel_123_not_in_the_build_is_no_slot() {
        let result = without_item(BuildXml::for_test(GEAR), "Jewel 123");

        assert!(matches!(result, Err(BuildError::NoSlot(slot)) if slot == "Jewel 123"));
    }
}
