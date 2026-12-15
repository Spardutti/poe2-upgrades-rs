use super::*;
use crate::trade::test_listing::listing;

const SPIRIT: &str = "# to Spirit";

fn stats() -> StatIndex {
    StatIndex::from_json(
        r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.a","text":"# to Spirit"},
            {"id":"explicit.b","text":"# to maximum Life"}]}]}"##,
    )
    .unwrap()
}

fn holding(line: &str) -> Listing {
    Listing {
        explicits: vec![line.to_owned()],
        ..listing("a")
    }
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

#[test]
fn ehp_loss_listing_with_plus_35_spirit_as_must_have_is_shown() {
    let must_have = [SPIRIT.to_owned()];

    assert!(!stays_hidden(
        HideReason::EhpLossTooBig,
        &holding("+35 to Spirit"),
        &must_have
    ));
}

#[test]
fn spirit_short_listing_with_must_have_line_stays_hidden() {
    let must_have = [SPIRIT.to_owned()];

    assert!(stays_hidden(
        HideReason::SpiritShort,
        &holding("+35 to Spirit"),
        &must_have
    ));
}

#[test]
fn not_better_listing_without_must_have_line_stays_hidden() {
    let must_have = [SPIRIT.to_owned()];

    assert!(stays_hidden(
        HideReason::NotBetter,
        &holding("+80 to maximum Life"),
        &must_have
    ));
}
