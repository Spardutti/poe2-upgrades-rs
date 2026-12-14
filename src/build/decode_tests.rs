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
