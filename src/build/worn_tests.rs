use super::*;
use crate::build::parse_item_text;

const BUILD: &str = r#"<PathOfBuilding2><Tree><Spec nodes="1,2"/></Tree><Items activeItemSet="1"><Item id="11">Old</Item><Item id="15">Ring</Item><ItemSet id="1"><Slot itemId="11" name="Boots"/><Slot name="Amulet" itemId="0"/><Slot name="Belt"/></ItemSet><ItemSet id="2"><Slot itemId="11" name="Boots"/></ItemSet></Items><Skills/></PathOfBuilding2>"#;

fn worn(build: &str, slot: &str, item: &str) -> Result<String, BuildError> {
    let item = parse_item_text(item).unwrap();
    with_item(BuildXml::for_test(build), slot, &item).map(|xml| xml.as_str().to_owned())
}

/// BUILD with "New" listed as item 16 and one slot tag changed.
fn expected(slot_before: &str, slot_after: &str) -> String {
    BUILD
        .replacen(
            r#"<Items activeItemSet="1">"#,
            "<Items activeItemSet=\"1\">\n<Item id=\"16\">\nNew\n</Item>",
            1,
        )
        .replacen(slot_before, slot_after, 1)
}

#[test]
fn r1_boots_with_item_11_point_at_new_item_16_when_15_is_the_highest_id() {
    assert_eq!(
        worn(BUILD, "Boots", "New").unwrap(),
        expected(
            r#"<Slot itemId="11" name="Boots"/>"#,
            r#"<Slot itemId="16" name="Boots"/>"#
        )
    );
}

#[test]
fn r6_set_1_keeps_its_boots_when_set_2_is_active() {
    let second = BUILD.replace(r#"activeItemSet="1""#, r#"activeItemSet="2""#);

    let text = worn(&second, "Boots", "New").unwrap();

    assert!(text.ends_with(
        r#"<ItemSet id="1"><Slot itemId="11" name="Boots"/><Slot name="Amulet" itemId="0"/><Slot name="Belt"/></ItemSet><ItemSet id="2"><Slot itemId="16" name="Boots"/></ItemSet></Items><Skills/></PathOfBuilding2>"#
    ));
}

#[test]
fn without_an_active_set_the_first_set_changes() {
    let unset = BUILD.replace(r#" activeItemSet="1""#, r#" weaponSet="1""#);

    let text = worn(&unset, "Boots", "New").unwrap();

    assert!(text.contains(r#"<ItemSet id="1"><Slot itemId="16" name="Boots"/>"#));
}

#[test]
fn r6_an_ampersand_and_angle_brackets_in_the_item_text_are_escaped() {
    let text = worn(BUILD, "Boots", "A & <b>").unwrap();

    assert!(text.contains("\nA &amp; &lt;b&gt;\n"));
}

#[test]
fn r8_an_empty_amulet_slot_with_item_id_0_gets_the_new_item() {
    assert_eq!(
        worn(BUILD, "Amulet", "New").unwrap(),
        expected(
            r#"<Slot name="Amulet" itemId="0"/>"#,
            r#"<Slot name="Amulet" itemId="16"/>"#
        )
    );
}

#[test]
fn r8_a_belt_slot_without_an_item_id_gets_one() {
    assert_eq!(
        worn(BUILD, "Belt", "New").unwrap(),
        expected(
            r#"<Slot name="Belt"/>"#,
            r#"<Slot itemId="16" name="Belt"/>"#
        )
    );
}

#[test]
fn the_first_item_of_a_build_without_items_is_item_1() {
    let bare = r#"<Items activeItemSet="1"><ItemSet id="1"><Slot name="Belt"/></ItemSet></Items>"#;

    assert!(
        worn(bare, "Belt", "New")
            .unwrap()
            .contains(r#"<Item id="1">"#)
    );
}

#[test]
fn a_slot_only_another_set_has_is_no_slot() {
    let other = BUILD.replace(r#"activeItemSet="1""#, r#"activeItemSet="2""#);

    let result = worn(&other, "Belt", "New");

    assert!(matches!(result, Err(BuildError::NoSlot(slot)) if slot == "Belt"));
}

#[test]
fn r10_slot_jewel_123_is_no_slot_even_when_the_set_names_it() {
    let socket = BUILD.replace(r#"name="Belt""#, r#"name="Jewel 123""#);

    let result = worn(&socket, "Jewel 123", "New");

    assert!(matches!(result, Err(BuildError::NoSlot(slot)) if slot == "Jewel 123"));
}
