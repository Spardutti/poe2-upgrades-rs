use super::*;

#[test]
fn league_conquerors_of_wraeclast_encodes_its_spaces() {
    assert_eq!(
        encode("Conquerors of Wraeclast"),
        "Conquerors%20of%20Wraeclast"
    );
}

#[test]
fn whisper_body_of_tok_is_token_tok_json() {
    assert_eq!(whisper_body("tok"), r#"{"token":"tok"}"#);
}

#[test]
fn a_slash_in_a_league_name_is_encoded() {
    assert_eq!(encode("a/b"), "a%2Fb");
}
