use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_PAD_INDIFFERENT;
use flate2::read::ZlibDecoder;
use std::io::Read;
use thiserror::Error;

/// The XML text of a build, as PoB saves it.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildXml(String);

impl BuildXml {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[cfg(test)]
    pub(crate) fn for_test(text: &str) -> Self {
        Self(text.to_owned())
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
}

/// Turns a pasted PoB export code (url-safe base64 of zlib data) into build XML.
pub fn decode_export_code(code: &str) -> Result<BuildXml, BuildError> {
    let code = code.trim();
    if code.is_empty() {
        return Err(BuildError::Empty);
    }
    let packed = URL_SAFE_PAD_INDIFFERENT.decode(code)?;
    let mut bytes = Vec::new();
    ZlibDecoder::new(packed.as_slice()).read_to_end(&mut bytes)?;
    let text = String::from_utf8(bytes).map_err(|_| BuildError::NotPobXml)?;
    if !(text.starts_with("<?xml") || text.starts_with("<PathOfBuilding2")) {
        return Err(BuildError::NotPobXml);
    }
    Ok(BuildXml(text))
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
}
