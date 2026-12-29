use super::*;
use crate::pob::Rarity;

const SPELL_LEVELS: &str = "explicit.stat_124131830";
const MORE_SPELL: [&str; 2] = ["explicit.stat_2886964002", "explicit.stat_586295982"];
const INCREASED_SPELL: &str = "explicit.stat_2974417149";
const MANA: &str = "explicit.stat_1050105434";
const HEART_OF_ICE: &str = "explicit.stat_309313137";
const CAST_ON_AILMENT: &str = "skill.cast_on_elemental_ailment";

fn stats() -> StatIndex {
    let json = format!(
        r##"{{"result":[{{"id":"explicit","entries":[
            {{"id":"{SPELL_LEVELS}","text":"# to Level of all Spell Skills"}},
            {{"id":"{}","text":"#% more Spell Damage"}},
            {{"id":"{}","text":"#% more Spell Damage"}},
            {{"id":"{INCREASED_SPELL}","text":"#% increased Spell Damage"}},
            {{"id":"{MANA}","text":"# to maximum Mana"}},
            {{"id":"{HEART_OF_ICE}","text":"Grants Skill: Heart of Ice"}}]}},
            {{"id":"skill","entries":[
            {{"id":"{CAST_ON_AILMENT}","text":"Grants Skill: Level # Cast on Elemental Ailment"}}]}}]}}"##,
        MORE_SPELL[0], MORE_SPELL[1]
    );
    StatIndex::from_json(&json).unwrap()
}

fn item(item_type: &str, explicits: &[&str]) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Sorrow Roar".to_owned(),
        base: "Gelid Staff".to_owned(),
        base_level: 0,
        item_type: item_type.to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: explicits.iter().map(|line| (*line).to_owned()).collect(),
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

#[test]
fn staff_100_increased_spell_damage_searches_the_more_spell_damage_ids() {
    let read = read_target_mods(&item("Staff", &["100% increased Spell Damage"]), &stats());

    assert_eq!(read.mods[0].ids, MORE_SPELL);
}

#[test]
fn wand_100_increased_spell_damage_keeps_the_increased_id() {
    let read = read_target_mods(&item("Wand", &["100% increased Spell Damage"]), &stats());

    assert_eq!(read.mods[0].ids, [INCREASED_SPELL]);
}

#[test]
fn plus_3_spell_levels_is_required_with_value_3() {
    let read = read_target_mods(
        &item("Staff", &["+3 to Level of all Spell Skills"]),
        &stats(),
    );

    let expected = TargetMod {
        line: "+3 to Level of all Spell Skills".to_owned(),
        ids: vec![SPELL_LEVELS.to_owned()],
        value: Some(3.0),
        required: true,
    };
    assert_eq!(read.mods, [expected]);
}

#[test]
fn fractured_grants_heart_of_ice_is_required_with_no_value() {
    let line = "Grants Skill: Heart of Ice";

    let read = read_target_mods(&item("Body Armour", &[line]), &stats());

    let expected = TargetMod {
        line: line.to_owned(),
        ids: vec![HEART_OF_ICE.to_owned()],
        value: None,
        required: true,
    };
    assert_eq!(read.mods, [expected]);
}

#[test]
fn an_amulets_level_20_cast_on_elemental_ailment_is_required_by_its_skill_id() {
    let line = "Grants Skill: Level 20 Cast on Elemental Ailment";
    let amulet = SlotItem {
        implicits: vec![line.to_owned()],
        ..item("Amulet", &[])
    };

    let read = read_target_mods(&amulet, &stats());

    let expected = TargetMod {
        line: line.to_owned(),
        ids: vec![CAST_ON_AILMENT.to_owned()],
        value: Some(20.0),
        required: true,
    };
    assert_eq!(read.mods, [expected]);
}

#[test]
fn a_staffs_granted_skill_stays_skipped() {
    let line = "Grants Skill: Level 20 Cast on Elemental Ailment";
    let staff = SlotItem {
        implicits: vec![line.to_owned()],
        ..item("Staff", &[])
    };

    assert_eq!(read_target_mods(&staff, &stats()).skipped, [line]);
}

#[test]
fn plus_154_mana_is_not_required_and_has_value_154() {
    let read = read_target_mods(&item("Staff", &["+154 to maximum Mana"]), &stats());

    assert_eq!(
        (read.mods[0].value, read.mods[0].required),
        (Some(154.0), false)
    );
}

#[test]
fn the_same_mod_twice_is_kept_once() {
    let read = read_target_mods(
        &item("Staff", &["+154 to maximum Mana", "+20 to maximum Mana"]),
        &stats(),
    );

    assert_eq!(read.mods.len(), 1);
}

#[test]
fn an_unknown_line_is_skipped_as_written() {
    let read = read_target_mods(&item("Staff", &["Bonded: +5 to Spirit"]), &stats());

    assert_eq!(read.skipped, ["Bonded: +5 to Spirit"]);
}

#[test]
fn adds_5_to_10_has_value_7_5() {
    assert_eq!(line_value("Adds 5 to 10 Fire Damage"), Some(7.5));
}

#[test]
fn a_line_without_numbers_has_no_value() {
    assert_eq!(line_value("Cannot be Frozen"), None);
}

#[test]
fn plus_2_fire_spell_levels_counts_as_skill_levels() {
    assert!(is_skill_levels("+2 to Level of all Fire Spell Skills"));
}

#[test]
fn spell_damage_is_not_skill_levels() {
    assert!(!is_skill_levels("100% increased Spell Damage"));
}

#[test]
fn cast_speed_30_for_4_seconds_has_value_30() {
    assert_eq!(
        line_value("30% increased Cast Speed if you've Killed Recently for 4 seconds"),
        Some(30.0)
    );
}
