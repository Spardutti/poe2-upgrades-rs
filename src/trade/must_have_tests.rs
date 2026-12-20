use super::*;

fn stats() -> StatIndex {
    StatIndex::from_json(
        r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.a","text":"# to Spirit"},
            {"id":"explicit.b","text":"# to maximum Life"}]}]}"##,
    )
    .unwrap()
}

#[test]
fn choices_of_two_spirit_rolls_and_life_are_life_then_spirit_once() {
    let lines = [
        "+30 to Spirit".to_owned(),
        "+80 to maximum Life".to_owned(),
        "+50 to Spirit".to_owned(),
    ];

    assert_eq!(
        choices(&lines, &stats()),
        ["# to Spirit", "# to maximum Life"]
    );
}

#[test]
fn choices_drop_a_line_the_trade_site_does_not_list() {
    let lines = ["+20% to Fire Resistance".to_owned()];

    assert_eq!(choices(&lines, &stats()), Vec::<String>::new());
}
