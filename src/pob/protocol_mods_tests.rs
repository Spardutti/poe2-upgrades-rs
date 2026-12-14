use super::*;
use crate::build::parse_item_text;

#[test]
fn slot_mods_request_for_a_sapphire_ring_is_xml_empty_and_mods_for_its_text() {
    let item = parse_item_text("Rarity: Rare\nSapphire Ring").unwrap();

    assert_eq!(
        encode_slot_mods_request(&item),
        "{\"xml\":\"\",\"mods_for\":\"Rarity: Rare\\nSapphire Ring\"}\n"
    );
}

#[test]
fn parses_slot_mods_reply_with_life_and_fire_res_lines_in_order() {
    let line = r#"{"slot_mods":["+149 to maximum Life","+45% to Fire Resistance"]}"#;

    assert_eq!(
        parse_reply(line).unwrap(),
        Reply::SlotMods(vec![
            "+149 to maximum Life".to_owned(),
            "+45% to Fire Resistance".to_owned()
        ])
    );
}
