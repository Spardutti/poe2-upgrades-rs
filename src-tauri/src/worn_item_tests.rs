use super::*;
use poe2_upgrades::pob::{ItemDefences, ItemRequirements, Rarity};
use poe2_upgrades::trade::{BaseMode, Currency, Sellers, UniqueMode};

fn form(slot: &str, spirit_needed: Option<f64>) -> TradeForm {
    TradeForm {
        current_code: String::new(),
        target_code: String::new(),
        slot: slot.to_owned(),
        target_slot: None,
        target_item_set: None,
        league: "Standard".to_owned(),
        budget: None,
        currency: Currency::Exalted,
        sellers: Sellers::All,
        keep_move_speed: true,
        keep_skills: true,
        base: BaseMode::Similar,
        unique_mode: UniqueMode::Copies,
        base_override: None,
        resist_penalty: None,
        must_have: Vec::new(),
        avoid: Vec::new(),
        spirit_needed,
        ignore_equipped: false,
        keep_resists: true,
    }
}

fn worn(line: &str) -> Worn {
    let item = SlotItem {
        rarity: Rarity::Rare,
        name: "Soul Salvation".to_owned(),
        base: "Enlightened Robe".to_owned(),
        base_level: 65,
        item_type: "Body Armour".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: Vec::new(),
        explicits: vec![line.to_owned()],
        same_kind_bases: Vec::new(),
        sub_type: None,
        item_level: None,
        defences: ItemDefences::default(),
        requirements: ItemRequirements::default(),
    };
    Worn {
        item: Some(item),
        spirit_free: 6.0,
        spirit_free_emptied: None,
    }
}

#[test]
fn r3_a_61_spirit_robe_with_6_free_and_nothing_typed_asks_for_55() {
    let read = min_spirit(&form("Body Armour", None), &worn("+61 to Spirit"));

    assert_eq!(read, Some(55.0));
}

#[test]
fn r3_a_typed_10_on_a_61_spirit_robe_asks_for_71() {
    let read = min_spirit(&form("Body Armour", Some(10.0)), &worn("+61 to Spirit"));

    assert_eq!(read, Some(71.0));
}

#[test]
fn r7_a_swap_weapon_with_spirit_asks_for_none() {
    let read = min_spirit(&form("Weapon 1 Swap", None), &worn("+61 to Spirit"));

    assert_eq!(read, None);
}

#[test]
fn boots_speed_reads_boots_only() {
    let boots = worn("25% increased Movement Speed");

    let read = ["Boots", "Gloves"].map(|slot| boots_speed(&form(slot, None), &boots));

    assert_eq!(read, [Some(25.0), None]);
}

#[test]
fn belt_charm_slots_reads_belts_only() {
    let belt = worn("Has 2 Charm Slots");

    let read = ["Belt", "Gloves"].map(|slot| belt_charm_slots(&form(slot, None), &belt));

    assert_eq!(read, [Some(2), None]);
}

#[test]
fn r4_a_blank_target_code_reads_as_no_target() {
    assert!(read_optional_target("  ", None).unwrap().is_none());
}

#[test]
fn r3_dropping_a_30_spirit_skill_from_a_61_spirit_robe_asks_for_25() {
    let robe = Worn {
        spirit_free_emptied: Some(-25.0),
        ..worn("+61 to Spirit")
    };

    assert_eq!(min_spirit(&form("Body Armour", None), &robe), Some(25.0));
}

#[test]
fn r3_dropping_a_skill_that_held_all_the_robes_spirit_asks_for_none() {
    let robe = Worn {
        spirit_free_emptied: Some(0.0),
        ..worn("+61 to Spirit")
    };

    assert_eq!(min_spirit(&form("Body Armour", None), &robe), None);
}
