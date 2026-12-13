use super::*;

const FIXTURE: &str = include_str!("../../tests/fixtures/trade_fetch.json");

#[test]
fn markup_with_a_bar_keeps_the_shown_text() {
    assert_eq!(
        plain_text("+22% to [Resistances|Lightning Resistance]"),
        "+22% to Lightning Resistance"
    );
}

#[test]
fn markup_without_a_bar_keeps_the_word() {
    assert_eq!(
        plain_text("28% increased [Lightning] Damage"),
        "28% increased Lightning Damage"
    );
}

#[test]
fn an_unclosed_bracket_stays_as_it_is() {
    assert_eq!(plain_text("a [b"), "a [b");
}

#[test]
fn fixture_fetch_first_listing_is_dusk_finger_for_1_alch() {
    let first = &parse_fetch(FIXTURE).unwrap()[0];

    let price = Price {
        amount: 1.0,
        currency: "alch".to_owned(),
    };
    assert_eq!(
        (
            first.name.as_str(),
            first.base.as_str(),
            first.price.as_ref(),
            first.seller.as_str()
        ),
        ("Dusk Finger", "Topaz Ring", Some(&price), "seller#0001")
    );
}

#[test]
fn fixture_fetch_implicit_reads_plus_22_lightning_resistance() {
    let first = &parse_fetch(FIXTURE).unwrap()[0];

    assert_eq!(first.implicits, ["+22% to Lightning Resistance"]);
}

#[test]
fn listing_without_price_has_price_none() {
    let json = r#"{"result":[{"id":"x","listing":{"account":{"name":"s"}},
        "item":{"rarity":"Magic","name":"","typeLine":"Azure Amulet of the Cloud","baseType":"Azure Amulet"}}]}"#;

    let listing = &parse_fetch(json).unwrap()[0];

    assert_eq!(
        (listing.price.as_ref(), listing.name.as_str()),
        (None, "Azure Amulet of the Cloud")
    );
}

#[test]
fn entry_with_hideout_token_tok_keeps_tok() {
    let json = r#"{"result":[{"id":"x","listing":{"account":{"name":"s"},"hideout_token":"tok"},
        "item":{"rarity":"Rare","name":"Dusk Finger","typeLine":"Topaz Ring","baseType":"Topaz Ring"}}]}"#;

    let listing = &parse_fetch(json).unwrap()[0];

    assert_eq!(listing.hideout_token.as_deref(), Some("tok"));
}

#[test]
fn fixture_first_listing_has_no_hideout_token() {
    let first = &parse_fetch(FIXTURE).unwrap()[0];

    assert_eq!(first.hideout_token, None);
}

#[test]
fn null_result_entry_is_dropped() {
    assert_eq!(parse_fetch(r#"{"result":[null]}"#).unwrap(), []);
}

fn property(json: &str) -> Option<String> {
    property_line(&serde_json::from_str(json).unwrap())
}

#[test]
fn energy_shield_47_reads_energy_shield_colon_47() {
    let json = r#"{"name":"[EnergyShield|Energy Shield]","values":[["47",1]],"displayMode":0}"#;

    assert_eq!(property(json).as_deref(), Some("Energy Shield: 47"));
}

#[test]
fn a_name_with_0_fills_in_the_value() {
    let json = r#"{"name":"Grants {0} Life","values":[["50",0]]}"#;

    assert_eq!(property(json).as_deref(), Some("Grants 50 Life"));
}

#[test]
fn a_line_without_values_is_dropped() {
    assert_eq!(property(r#"{"name":"Helmet","values":[]}"#), None);
}
