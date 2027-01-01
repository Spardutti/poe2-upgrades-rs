use super::*;
use crate::pob::Rarity;

fn stats() -> StatIndex {
    StatIndex::from_json(
        r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.a","text":"# to Spirit"},
            {"id":"explicit.b","text":"# to maximum Life"},
            {"id":"explicit.c","text":"#% increased effect of Archon Buffs on you"},
            {"id":"explicit.s","text":"#% increased Slowing Potency of Debuffs on You"},
            {"id":"explicit.d","text":"#% increased Spell Damage"},
            {"id":"explicit.e","text":"#% more Spell Damage"}]}]}"##,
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
        choices(&lines, &belt(&[]), &stats()),
        ["# to Spirit", "# to maximum Life"]
    );
}

#[test]
fn r2_the_picker_offers_20_reduced_slowing_potency_as_reduced() {
    let lines = ["20% reduced Slowing Potency of Debuffs on You".to_owned()];

    assert_eq!(
        choices(&lines, &belt(&[]), &stats()),
        ["#% reduced Slowing Potency of Debuffs on You"]
    );
}

#[test]
fn choices_drop_a_line_the_trade_site_does_not_list() {
    let lines = ["+20% to Fire Resistance".to_owned()];

    assert_eq!(choices(&lines, &belt(&[]), &stats()), Vec::<String>::new());
}

#[test]
fn choices_add_the_targets_desecrated_archon_line_no_base_rolls() {
    let lines = ["+80 to maximum Life".to_owned()];
    let target = belt(&["39% increased effect of Archon Buffs on you"]);

    assert_eq!(
        choices(&lines, &target, &stats()),
        [
            "# to maximum Life",
            "#% increased effect of Archon Buffs on you"
        ]
    );
}

#[test]
fn a_staffs_own_increased_spell_damage_is_offered_as_more_spell_damage() {
    let mut target = belt(&["100% increased Spell Damage"]);
    target.item_type = "Staff".to_owned();

    assert_eq!(choices(&[], &target, &stats()), ["#% more Spell Damage"]);
}

fn belt(explicits: &[&str]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Carrion Girdle".to_owned(),
        base: "Mail Belt".to_owned(),
        base_level: 0,
        item_type: "Belt".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}
