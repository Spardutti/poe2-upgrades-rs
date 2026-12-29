use super::*;
use crate::pob::protocol::{Reply, parse_reply};

const GALE_LOOP: &str = r#"{"slot_item":{"rarity":"RARE","name":"Gale Loop","base":"Sapphire Ring","base_level":12,"item_type":"Ring","enchants":[],"runes":[],"sockets":2,"implicits":["+25% to Cold Resistance"],"explicits":["+30% to Fire Resistance"],"same_kind_bases":[{"name":"Ruby Ring","level":8}],"item_level":81,"defences":{"armour":0,"evasion":0,"energy_shield":0},"requirements":{"level":45,"str":0,"dex":0,"int":31}}}"#;

const DOOM_STRIDE: &str = r#"{"slot_item":{"rarity":"RARE","name":"Doom Stride","base":"Flax Sandals","base_level":5,"item_type":"Boots","enchants":[],"runes":[],"sockets":2,"implicits":[],"explicits":[],"same_kind_bases":[],"sub_type":"Evasion/Energy Shield","item_level":70,"defences":{"armour":0,"evasion":112,"energy_shield":46},"requirements":{"level":52,"str":0,"dex":28,"int":0}}}"#;

fn parsed(line: &str) -> SlotItem {
    match parse_reply(line).unwrap() {
        Reply::SlotItem(Some(item)) => item,
        other => panic!("expected a slot item, got {other:?}"),
    }
}

#[test]
fn parses_slot_item_reply_rare_gale_loop_with_its_fire_res_line() {
    let expected = SlotItem {
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 12,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 2,
        implicits: vec!["+25% to Cold Resistance".to_owned()],
        explicits: vec!["+30% to Fire Resistance".to_owned()],
        same_kind_bases: vec![BaseChoice {
            name: "Ruby Ring".to_owned(),
            level: 8,
        }],
        sub_type: None,
        item_level: Some(81),
        defences: ItemDefences::default(),
        requirements: ItemRequirements {
            level: 45,
            str: 0,
            dex: 0,
            int: 31,
        },
    };
    assert_eq!(parsed(GALE_LOOP), expected);
}

#[test]
fn doom_stride_reads_evasion_112_and_energy_shield_46() {
    let expected = ItemDefences {
        armour: 0.0,
        evasion: 112.0,
        energy_shield: 46.0,
    };
    assert_eq!(parsed(DOOM_STRIDE).defences, expected);
}

#[test]
fn doom_stride_asks_level_52_and_28_dex() {
    let expected = ItemRequirements {
        level: 52,
        str: 0,
        dex: 28,
        int: 0,
    };
    assert_eq!(parsed(DOOM_STRIDE).requirements, expected);
}

#[test]
fn an_item_without_an_item_level_reads_none() {
    let line = GALE_LOOP.replace(r#""item_level":81"#, r#""item_level":null"#);

    assert_eq!(parsed(&line).item_level, None);
}

#[test]
fn parses_slot_item_reply_with_null_as_none() {
    assert_eq!(
        parse_reply(r#"{"slot_item":null}"#).unwrap(),
        Reply::SlotItem(None)
    );
}
