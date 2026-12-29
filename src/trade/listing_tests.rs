use super::*;

const FIXTURE: &str = include_str!("../../tests/fixtures/trade_fetch.json");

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

fn mods_item(mods: &str) -> Listing {
    let json = format!(
        r#"{{"result":[{{"id":"x","listing":{{"account":{{"name":"s"}}}},
        "item":{{"rarity":"Rare","name":"Gale Stride","typeLine":"Leather Boots","baseType":"Leather Boots",{mods}}}}}]}}"#
    );
    parse_fetch(&json).unwrap().remove(0)
}

#[test]
fn fractured_30_speed_then_explicit_life_reads_explicits_speed_then_life() {
    let listing = mods_item(
        r#""fracturedMods":[{"description":"30% increased Movement Speed"}],
        "explicitMods":[{"description":"+80 to maximum [Life]"}]"#,
    );

    assert_eq!(
        listing.explicits,
        ["30% increased Movement Speed", "+80 to maximum Life"]
    );
}

#[test]
fn explicit_life_then_desecrated_20_fire_reads_explicits_life_then_fire() {
    let listing = mods_item(
        r#""explicitMods":[{"description":"+80 to maximum Life"}],
        "desecratedMods":[{"description":"+20% to [Resistances|Fire Resistance]"}]"#,
    );

    assert_eq!(
        listing.explicits,
        ["+80 to maximum Life", "+20% to Fire Resistance"]
    );
}

#[test]
fn boots_with_only_fractured_30_speed_read_listing_move_speed_30() {
    let listing = mods_item(r#""fracturedMods":[{"description":"30% increased Movement Speed"}]"#);

    assert_eq!(crate::trade::move_speed::listing_move_speed(&listing), 30.0);
}

#[test]
fn dusk_finger_keeps_its_poecdn_icon_url() {
    let first = &parse_fetch(FIXTURE).unwrap()[0];

    assert_eq!(
        first.icon.as_deref(),
        Some("https://web.poecdn.com/gen/image/WzI1LDE0/abc123/Ring.png")
    );
}

#[test]
fn dusk_finger_reads_item_level_47_and_requires_level_40() {
    let first = &parse_fetch(FIXTURE).unwrap()[0];

    assert_eq!(
        (first.item_level, first.required_level),
        (Some(47), Some(40))
    );
}

#[test]
fn a_listing_without_icon_or_requirements_has_neither() {
    let json = r#"{"result":[{"id":"a","listing":{"price":null,"account":{"name":"s"}},"item":{"rarity":"Rare","name":"","typeLine":"Topaz Ring","baseType":"Topaz Ring"}}]}"#;

    let only = &parse_fetch(json).unwrap()[0];

    assert_eq!(
        (only.icon.as_deref(), only.item_level, only.required_level),
        (None, None, None)
    );
}

#[test]
fn a_granted_skill_is_listed_after_the_properties() {
    let json = r#"{"result":[{"id":"x","listing":{"account":{"name":"s"}},
        "item":{"rarity":"Rare","name":"Honour Gorget","typeLine":"Absent Amulet","baseType":"Absent Amulet",
        "properties":[{"name":"Quality","values":[["+50%",1]]}],
        "grantedSkills":[{"name":"Grants Skill","values":[["Level 20 Cast on Elemental Ailment",25]]}]}}]}"#;

    assert_eq!(
        parse_fetch(json).unwrap()[0].properties,
        [
            "Quality: +50%",
            "Grants Skill: Level 20 Cast on Elemental Ailment"
        ]
    );
}

#[test]
fn two_rune_sockets_and_a_jewel_socket_count_2_and_a_missing_field_counts_0() {
    let bare = parse_fetch(FIXTURE).unwrap()[0].sockets;
    let mut json: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    json["result"][0]["item"]["sockets"] = serde_json::json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }, { "group": 2, "type": "jewel" }]);

    let two = parse_fetch(&json.to_string()).unwrap()[0].sockets;

    assert_eq!((bare, two), (0, 2));
}
