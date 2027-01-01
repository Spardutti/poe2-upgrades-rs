use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_PAD_INDIFFERENT;
use flate2::read::ZlibDecoder;
use std::io::Read;
use thiserror::Error;

mod build_tag;
mod empty_slot;
mod encode;
mod item;
mod item_sets;
mod level;
mod penalty;
mod summary;
mod worn;

pub use empty_slot::without_item;
pub use encode::encode_export_code;
pub use item::{ItemText, parse_item_text};
pub use item_sets::{ItemSetChoice, item_sets, with_item_set};
pub use level::character_level;
pub use penalty::ResistPenalty;
pub use summary::{BuildSummary, build_summary};
pub use worn::with_item;

/// The XML text of a build, as PoB saves it, plus the act penalty to use in place of its own.
#[derive(Debug, Clone)]
pub struct BuildXml {
    text: String,
    resist_penalty: Option<ResistPenalty>,
}

impl BuildXml {
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// None keeps the penalty saved in the build.
    pub fn with_resist_penalty(self, penalty: Option<ResistPenalty>) -> Self {
        Self {
            resist_penalty: penalty,
            ..self
        }
    }

    pub(crate) fn resist_penalty(&self) -> Option<ResistPenalty> {
        self.resist_penalty
    }

    #[cfg(test)]
    pub(crate) fn for_test(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            resist_penalty: None,
        }
    }
}

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("the build code is empty")]
    Empty,
    #[error("the build code is not valid base64: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("the build code does not unpack: {0}")]
    Inflate(#[from] std::io::Error),
    #[error("the build code does not hold a PoE2 build")]
    NotPobXml,
    #[error("the item text is empty")]
    EmptyItem,
    #[error("the build has no gear slot named {0}")]
    NoSlot(String),
    #[error("the target build has no item set {0}")]
    NoItemSet(String),
}

/// Turns a pasted PoB export code (base64 of zlib data, either alphabet) into build XML.
pub fn decode_export_code(code: &str) -> Result<BuildXml, BuildError> {
    let code = code.trim();
    if code.is_empty() {
        return Err(BuildError::Empty);
    }
    let packed = URL_SAFE_PAD_INDIFFERENT.decode(code.replace('+', "-").replace('/', "_"))?;
    let mut bytes = Vec::new();
    ZlibDecoder::new(packed.as_slice()).read_to_end(&mut bytes)?;
    let text = String::from_utf8(bytes).map_err(|_| BuildError::NotPobXml)?;
    if !after_xml_declaration(&text).starts_with("<PathOfBuilding2") {
        return Err(BuildError::NotPobXml);
    }
    Ok(BuildXml {
        text,
        resist_penalty: None,
    })
}

fn after_xml_declaration(text: &str) -> &str {
    let body = match text.strip_prefix("<?xml") {
        Some(rest) => rest.split_once("?>").map_or("", |(_, after)| after),
        None => text,
    };
    body.trim_start()
}

#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
