use super::*;
use crate::build::{ResistPenalty, parse_item_text};
use crate::pob::{BaseChoice, GearSlot, Rarity};

const STATS: &str = r#"{"combined_dps":1,"life":2,"fire_res":3,"cold_res":4,"lightning_res":5,"chaos_res":6,"total_ehp":7,"spirit_unreserved":8,"missing_fire_res":0,"missing_cold_res":0,"missing_lightning_res":5,"missing_chaos_res":75,"chaos_immune":false}"#;

#[test]
fn request_keeps_multiline_xml_on_one_line() {
    let xml = BuildXml::for_test("a\nb");

    assert_eq!(encode_request(&xml), "{\"xml\":\"a\\nb\"}\n");
}

#[test]
fn parses_ready_reply() {
    assert_eq!(parse_reply("\"ready\"").unwrap(), Reply::Ready);
}

#[test]
fn parses_unreadable_item_reply() {
    assert_eq!(
        parse_reply("\"unreadable_item\"").unwrap(),
        Reply::UnreadableItem
    );
}

#[test]
fn parses_stats_reply() {
    let line = r#"{"stats":{"combined_dps":1234.5,"life":3000,"fire_res":75,"cold_res":75,"lightning_res":70,"chaos_res":-10,"total_ehp":9000,"spirit_unreserved":12,"missing_fire_res":0,"missing_cold_res":0,"missing_lightning_res":5,"missing_chaos_res":85,"chaos_immune":false}}"#;

    let expected = BuildStats {
        combined_dps: 1234.5,
        life: 3000.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 70.0,
        chaos_res: -10.0,
        total_ehp: 9000.0,
        spirit: 0.0,
        spirit_unreserved: 12.0,
        energy_shield: 0.0,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 5.0,
        missing_chaos_res: 85.0,
        chaos_immune: false,
        attributes: crate::pob::Attributes::default(),
    };
    assert_eq!(parse_reply(line).unwrap(), Reply::Stats(expected));
}

#[test]
fn parses_error_reply() {
    let reply = parse_reply(r#"{"error":"bad xml"}"#).unwrap();

    assert_eq!(reply, Reply::Error("bad xml".to_owned()));
}

#[test]
fn trial_request_carries_xml_and_item() {
    let xml = BuildXml::for_test("x");
    let item = parse_item_text("Rarity: Rare").unwrap();

    assert_eq!(
        encode_trial_request(&xml, &item),
        "{\"xml\":\"x\",\"item\":\"Rarity: Rare\"}\n"
    );
}

#[test]
fn parses_trial_reply_with_ring_1_and_ring_2() {
    let line = format!(
        r#"{{"trial":{{"before":{STATS},"slots":[{{"slot":"Ring 1","replacing":"Gale Loop","stats":{STATS}}},{{"slot":"Ring 2","replacing":"Bone Coil","stats":{STATS}}}]}}}}"#
    );

    let Reply::Trial(trial) = parse_reply(&line).unwrap() else {
        panic!("expected a trial reply");
    };
    let slots: Vec<(&str, Option<&str>)> = trial
        .slots
        .iter()
        .map(|s| (s.slot.as_str(), s.replacing.as_deref()))
        .collect();
    assert_eq!(
        slots,
        [("Ring 1", Some("Gale Loop")), ("Ring 2", Some("Bone Coil"))]
    );
}

#[test]
fn parses_trial_slot_with_null_replacing_as_none() {
    let line = format!(
        r#"{{"trial":{{"before":{STATS},"slots":[{{"slot":"Ring 2","replacing":null,"stats":{STATS}}}]}}}}"#
    );

    let Reply::Trial(trial) = parse_reply(&line).unwrap() else {
        panic!("expected a trial reply");
    };
    assert_eq!(trial.slots[0].replacing, None);
}

#[test]
fn rejects_stats_with_unknown_field() {
    let line = r#"{"stats":{"combined_dps":1,"life":1,"fire_res":1,"cold_res":1,"lightning_res":1,"chaos_res":1,"total_ehp":7,"spirit_unreserved":8,"missing_fire_res":0,"missing_cold_res":0,"missing_lightning_res":5,"missing_chaos_res":75,"chaos_immune":false,"mana":1}}"#;

    assert!(matches!(parse_reply(line), Err(PobError::BadReply(_))));
}

#[test]
fn slot_item_request_carries_xml_and_slot() {
    let xml = BuildXml::for_test("x");

    assert_eq!(
        encode_slot_item_request(&xml, "Ring 1"),
        "{\"xml\":\"x\",\"slot\":\"Ring 1\"}\n"
    );
}

#[test]
fn parses_slot_item_reply_rare_gale_loop_with_its_fire_res_line() {
    let line = r#"{"slot_item":{"rarity":"RARE","name":"Gale Loop","base":"Sapphire Ring","base_level":12,"item_type":"Ring","enchants":[],"runes":[],"implicits":["+25% to Cold Resistance"],"explicits":["+30% to Fire Resistance"],"same_kind_bases":[{"name":"Ruby Ring","level":8}]}}"#;

    let expected = SlotItem {
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 12,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        implicits: vec!["+25% to Cold Resistance".to_owned()],
        explicits: vec!["+30% to Fire Resistance".to_owned()],
        same_kind_bases: vec![BaseChoice {
            name: "Ruby Ring".to_owned(),
            level: 8,
        }],
        sub_type: None,
    };
    assert_eq!(parse_reply(line).unwrap(), Reply::SlotItem(Some(expected)));
}

#[test]
fn parses_slot_item_reply_with_null_as_none() {
    assert_eq!(
        parse_reply(r#"{"slot_item":null}"#).unwrap(),
        Reply::SlotItem(None)
    );
}

#[test]
fn calc_request_for_act3_build_sends_resist_penalty_3() {
    let xml = BuildXml::for_test("x").with_resist_penalty(Some(ResistPenalty::Act3));

    assert_eq!(
        encode_request(&xml),
        "{\"xml\":\"x\",\"resist_penalty\":3}\n"
    );
}

#[test]
fn trial_request_for_endgame_build_sends_resist_penalty_7() {
    let xml = BuildXml::for_test("x").with_resist_penalty(Some(ResistPenalty::Endgame));
    let item = parse_item_text("Rarity: Rare").unwrap();

    assert_eq!(
        encode_trial_request(&xml, &item),
        "{\"xml\":\"x\",\"item\":\"Rarity: Rare\",\"resist_penalty\":7}\n"
    );
}

#[test]
fn slot_request_leaves_out_the_resist_penalty() {
    let xml = BuildXml::for_test("x").with_resist_penalty(Some(ResistPenalty::Act3));

    assert_eq!(
        encode_slot_item_request(&xml, "Boots"),
        "{\"xml\":\"x\",\"slot\":\"Boots\"}\n"
    );
}

#[test]
fn gear_request_sends_gear_true_with_the_xml() {
    let xml = BuildXml::for_test("x").with_resist_penalty(Some(ResistPenalty::Act3));

    assert_eq!(encode_gear_request(&xml), "{\"xml\":\"x\",\"gear\":true}\n");
}

#[test]
fn a_gear_reply_with_an_empty_helmet_parses_to_one_slot() {
    let line = r#"{"gear":[{"slot":"Helmet","item":null,"locked":false}]}"#;

    let expected = GearSlot {
        slot: "Helmet".to_owned(),
        item: None,
        locked: false,
    };
    assert_eq!(parse_reply(line).unwrap(), Reply::Gear(vec![expected]));
}
