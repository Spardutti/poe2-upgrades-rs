use super::BuildXml;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::Write;

pub fn encode_export_code(xml: &BuildXml) -> String {
    let mut packed = ZlibEncoder::new(Vec::new(), Compression::best());
    let bytes = packed
        .write_all(xml.as_str().as_bytes())
        .and_then(|()| packed.finish())
        .expect("writing to a Vec never fails");
    URL_SAFE.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::decode_export_code;

    #[test]
    fn r6_a_build_encoded_then_decoded_reads_the_same_text() {
        let text = "<PathOfBuilding2><Notes>50% é — &amp;</Notes></PathOfBuilding2>";

        let code = encode_export_code(&BuildXml::for_test(text));

        assert_eq!(decode_export_code(&code).unwrap().as_str(), text);
    }

    #[test]
    fn a_code_has_no_plus_or_slash_so_it_survives_in_a_link() {
        let text: String = (0..4000).map(|n| format!("{} ", n * 7919)).collect();

        let code = encode_export_code(&BuildXml::for_test(&text));

        assert_eq!(code.find(['+', '/']), None);
    }
}
