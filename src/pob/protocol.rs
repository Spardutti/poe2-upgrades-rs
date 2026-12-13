use super::PobError;
use super::stats::{BuildStats, ItemTrial};
use crate::build::{BuildXml, ItemText};
use serde::{Deserialize, Serialize};

/// One line the bridge writes to stdout.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Reply {
    Ready,
    Stats(BuildStats),
    Trial(ItemTrial),
    SlotItem(Option<String>),
    Error(String),
}

#[derive(Serialize)]
struct Request<'a> {
    xml: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    item: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slot: Option<&'a str>,
}

impl Request<'_> {
    fn to_line(&self) -> String {
        let mut line = serde_json::to_string(self).expect("a struct of strings always serializes");
        line.push('\n');
        line
    }
}

/// One JSON line, ending in a newline, asking the bridge to calculate this build.
pub(crate) fn encode_request(xml: &BuildXml) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: None,
        slot: None,
    };
    request.to_line()
}

/// Asks the bridge for the text of the item the build wears in slot.
pub(crate) fn encode_slot_item_request(xml: &BuildXml, slot: &str) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: None,
        slot: Some(slot),
    };
    request.to_line()
}

/// Like encode_request, plus the item for the bridge to try in each slot it fits.
pub(crate) fn encode_trial_request(xml: &BuildXml, item: &ItemText) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: Some(item.as_str()),
        slot: None,
    };
    request.to_line()
}

pub(crate) fn parse_reply(line: &str) -> Result<Reply, PobError> {
    Ok(serde_json::from_str(line)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::parse_item_text;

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
            spirit_unreserved: 12.0,
            missing_fire_res: 0.0,
            missing_cold_res: 0.0,
            missing_lightning_res: 5.0,
            missing_chaos_res: 85.0,
            chaos_immune: false,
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
    fn parses_slot_item_reply_with_text() {
        let reply = parse_reply(r#"{"slot_item":"Rarity: Rare\nGale Loop"}"#).unwrap();

        assert_eq!(
            reply,
            Reply::SlotItem(Some("Rarity: Rare\nGale Loop".to_owned()))
        );
    }

    #[test]
    fn parses_slot_item_reply_with_null_as_none() {
        assert_eq!(
            parse_reply(r#"{"slot_item":null}"#).unwrap(),
            Reply::SlotItem(None)
        );
    }
}
