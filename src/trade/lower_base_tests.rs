use super::*;

fn base(name: &str, level: u8) -> BaseChoice {
    BaseChoice {
        name: name.to_owned(),
        level,
    }
}

fn boots(bases: &[(&str, u8)]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Storm Track".to_owned(),
        base: "Ironclad Greaves".to_owned(),
        base_level: 45,
        item_type: "Boots".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: Vec::new(),
        same_kind_bases: bases
            .iter()
            .map(|(name, level)| base(name, *level))
            .collect(),
        sub_type: None,
    }
}

const GREAVES: [(&str, u8); 6] = [
    ("Rough Greaves", 0),
    ("Iron Greaves", 11),
    ("Bronze Greaves", 16),
    ("Trimmed Greaves", 27),
    ("Stone Greaves", 33),
    ("Ironclad Greaves", 45),
];

#[test]
fn boots_needing_45_at_level_33_offer_stone_greaves_at_33() {
    assert_eq!(
        lower_base(&boots(&GREAVES), 33),
        Some(base("Stone Greaves", 33))
    );
}

#[test]
fn level_32_offers_the_level_27_base() {
    assert_eq!(
        lower_base(&boots(&GREAVES), 32),
        Some(base("Trimmed Greaves", 27))
    );
}

#[test]
fn level_10_with_lowest_base_at_11_offers_nothing() {
    let target = boots(&[("Iron Greaves", 11), ("Bronze Greaves", 16)]);

    assert_eq!(lower_base(&target, 10), None);
}

#[test]
fn two_bases_tied_at_33_offer_the_first_listed() {
    let target = boots(&[("Stone Greaves", 33), ("Tied Greaves", 33)]);

    assert_eq!(lower_base(&target, 40), Some(base("Stone Greaves", 33)));
}

#[test]
fn swap_to_iron_greaves_sets_base_and_level_11() {
    let mut target = boots(&GREAVES);

    swap_base(&mut target, "Iron Greaves").unwrap();

    assert_eq!(
        (target.base.as_str(), target.base_level),
        ("Iron Greaves", 11)
    );
}

#[test]
fn swap_to_a_ring_on_boots_fails_not_same_kind() {
    let mut target = boots(&GREAVES);

    let error = swap_base(&mut target, "Ruby Ring").unwrap_err();

    assert_eq!(
        (error.to_string(), target.base.as_str()),
        (
            "Ruby Ring is not a base of the same kind".to_owned(),
            "Ironclad Greaves"
        )
    );
}

#[test]
fn swapping_the_base_drops_the_old_base_implicit() {
    let mut target = boots(&GREAVES);
    target.implicits = vec!["+25% to Cold Resistance".to_owned()];

    swap_base(&mut target, "Iron Greaves").unwrap();

    assert_eq!(target.implicits, Vec::<String>::new());
}

#[test]
fn swapping_a_unique_base_fails_and_keeps_it() {
    let mut target = boots(&GREAVES);
    target.rarity = Rarity::Unique;

    let error = swap_base(&mut target, "Iron Greaves").unwrap_err();

    assert_eq!(
        (error.to_string(), target.base.as_str()),
        (
            "a unique always keeps its own base".to_owned(),
            "Ironclad Greaves"
        )
    );
}
