use super::PobError;
use super::stats::{BuildStats, ItemTrial};
use super::{GearSlot, SlotItem};
use crate::build::{BuildXml, ItemText, ResistPenalty};
use serde::{Deserialize, Serialize};

/// One line the bridge writes to stdout.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Reply {
    Ready,
    Stats(BuildStats),
    Trial(ItemTrial),
    SlotItem(Option<SlotItem>),
    Gear(Vec<GearSlot>),
    SlotMods(Vec<String>),
    UnreadableItem,
    Error(String),
}

#[derive(Serialize)]
struct Request<'a> {
    xml: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    item: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slot: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resist_penalty: Option<u8>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    gear: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    plain: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    mods_for: Option<&'a str>,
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
        resist_penalty: pob_penalty(xml),
        gear: false,
        plain: false,
        mods_for: None,
    };
    request.to_line()
}

/// Asks the bridge for the text of the item the build wears in slot.
pub(crate) fn encode_slot_item_request(xml: &BuildXml, slot: &str) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: None,
        slot: Some(slot),
        resist_penalty: None,
        gear: false,
        plain: false,
        mods_for: None,
    };
    request.to_line()
}

/// Asks the bridge for a plain base this character can wear in slot.
pub(crate) fn encode_plain_item_request(xml: &BuildXml, slot: &str) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: None,
        slot: Some(slot),
        resist_penalty: None,
        gear: false,
        plain: true,
        mods_for: None,
    };
    request.to_line()
}

/// Like encode_request, plus the item for the bridge to try in each slot it fits.
pub(crate) fn encode_trial_request(xml: &BuildXml, item: &ItemText) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: Some(item.as_str()),
        slot: None,
        resist_penalty: pob_penalty(xml),
        gear: false,
        plain: false,
        mods_for: None,
    };
    request.to_line()
}

/// Asks the bridge for the mod lines that can roll on item's base; no build is loaded.
pub(crate) fn encode_slot_mods_request(item: &ItemText) -> String {
    let request = Request {
        xml: "",
        item: None,
        slot: None,
        resist_penalty: None,
        gear: false,
        plain: false,
        mods_for: Some(item.as_str()),
    };
    request.to_line()
}

/// Asks the bridge for every gear slot of the build in one load.
pub(crate) fn encode_gear_request(xml: &BuildXml) -> String {
    let request = Request {
        xml: xml.as_str(),
        item: None,
        slot: None,
        resist_penalty: None,
        gear: true,
        plain: false,
        mods_for: None,
    };
    request.to_line()
}

fn pob_penalty(xml: &BuildXml) -> Option<u8> {
    xml.resist_penalty().map(ResistPenalty::pob_index)
}

pub(crate) fn parse_reply(line: &str) -> Result<Reply, PobError> {
    Ok(serde_json::from_str(line)?)
}

#[cfg(test)]
#[path = "protocol_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "protocol_mods_tests.rs"]
mod mods_tests;
