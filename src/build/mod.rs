use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_PAD_INDIFFERENT;
use flate2::read::ZlibDecoder;
use std::io::Read;
use thiserror::Error;

mod build_tag;
mod item;
mod level;
mod penalty;
mod request;
mod summary;

pub use item::{ItemText, parse_item_text};
pub use level::character_level;
pub use penalty::ResistPenalty;
pub use request::{Request, read_request};
pub use summary::{BuildSummary, build_summary};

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
mod tests {
    use super::*;

    const EMPTY_BUILD_CODE: &str = "eJyzCUgsyfBPcyrNzEnJzEs30rcDAD2QBkw=";

    #[test]
    fn decodes_code_ejyzcugsy_to_empty_pathofbuilding2_xml() {
        let xml = decode_export_code(EMPTY_BUILD_CODE).unwrap();

        assert_eq!(xml.as_str(), "<PathOfBuilding2/>");
    }

    #[test]
    fn decodes_code_with_surrounding_whitespace() {
        let xml = decode_export_code(&format!("  {EMPTY_BUILD_CODE}\n")).unwrap();

        assert_eq!(xml.as_str(), "<PathOfBuilding2/>");
    }

    #[test]
    fn rejects_blank_code_as_empty() {
        assert!(matches!(decode_export_code("   "), Err(BuildError::Empty)));
    }

    #[test]
    fn rejects_non_base64_code() {
        assert!(matches!(
            decode_export_code("not a code!"),
            Err(BuildError::Base64(_))
        ));
    }

    #[test]
    fn rejects_base64_that_is_not_zlib() {
        assert!(matches!(
            decode_export_code("bm90IHpsaWI="),
            Err(BuildError::Inflate(_))
        ));
    }

    #[test]
    fn rejects_zlib_text_that_is_not_a_build() {
        let result = decode_export_code("eJzLSM3JyQcABiwCFQ==");

        assert!(matches!(result, Err(BuildError::NotPobXml)));
    }

    #[test]
    fn rejects_poe1_build_xml() {
        let poe1 = "eJyzsa_IzVEoSy0qzszPs1Uy1DNQsrezCUgsyfBPcyrNzEnJzEu3s9FHEwAA720Sgw==";

        assert!(matches!(
            decode_export_code(poe1),
            Err(BuildError::NotPobXml)
        ));
    }

    #[test]
    fn decodes_code_in_standard_base64_alphabet() {
        let xml = decode_export_code("eJyzCUgsyfBPcyrNzEnJzEs3UsizVTI0UtK3AwBv0we+").unwrap();

        assert_eq!(xml.as_str(), "<PathOfBuilding2 n=\"12\"/>");
    }

    #[test]
    fn decoded_build_has_no_resist_penalty() {
        let xml = decode_export_code(EMPTY_BUILD_CODE).unwrap();

        assert_eq!(xml.resist_penalty(), None);
    }

    #[test]
    fn with_resist_penalty_act2_reads_back_act2() {
        let xml = BuildXml::for_test("x").with_resist_penalty(Some(ResistPenalty::Act2));

        assert_eq!(
            (xml.as_str(), xml.resist_penalty()),
            ("x", Some(ResistPenalty::Act2))
        );
    }
}
