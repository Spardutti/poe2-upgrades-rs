use super::PobError;
use crate::build::BuildXml;
use serde::{Deserialize, Serialize};

/// The numbers PoB shows in its sidebar for the build's main skill.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildStats {
    pub combined_dps: f64,
    pub life: f64,
    pub fire_res: f64,
    pub cold_res: f64,
    pub lightning_res: f64,
    pub chaos_res: f64,
}

/// One line the bridge writes to stdout.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Reply {
    Ready,
    Stats(BuildStats),
    Error(String),
}

#[derive(Serialize)]
struct Request<'a> {
    xml: &'a str,
}

/// One JSON line, ending in a newline, asking the bridge to calculate this build.
pub(crate) fn encode_request(xml: &BuildXml) -> String {
    let request = Request { xml: xml.as_str() };
    let mut line =
        serde_json::to_string(&request).expect("a struct of one string always serializes");
    line.push('\n');
    line
}

pub(crate) fn parse_reply(line: &str) -> Result<Reply, PobError> {
    Ok(serde_json::from_str(line)?)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let line = r#"{"stats":{"combined_dps":1234.5,"life":3000,"fire_res":75,"cold_res":75,"lightning_res":70,"chaos_res":-10}}"#;

        let expected = BuildStats {
            combined_dps: 1234.5,
            life: 3000.0,
            fire_res: 75.0,
            cold_res: 75.0,
            lightning_res: 70.0,
            chaos_res: -10.0,
        };
        assert_eq!(parse_reply(line).unwrap(), Reply::Stats(expected));
    }

    #[test]
    fn parses_error_reply() {
        let reply = parse_reply(r#"{"error":"bad xml"}"#).unwrap();

        assert_eq!(reply, Reply::Error("bad xml".to_owned()));
    }

    #[test]
    fn rejects_stats_with_unknown_field() {
        let line = r#"{"stats":{"combined_dps":1,"life":1,"fire_res":1,"cold_res":1,"lightning_res":1,"chaos_res":1,"mana":1}}"#;

        assert!(matches!(parse_reply(line), Err(PobError::BadReply(_))));
    }
}
