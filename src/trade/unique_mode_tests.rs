use super::*;

fn belt(rarity: Rarity) -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity,
        name: "Ingenuity".to_owned(),
        base: "Heavy Belt".to_owned(),
        base_level: 8,
        item_type: "Belt".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: vec!["20% increased Stun Threshold".to_owned()],
        explicits: vec!["+40 to maximum Life".to_owned()],
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

#[test]
fn rares_mode_turns_a_unique_into_a_blank_rare_of_its_base() {
    let mut target = belt(Rarity::Unique);

    apply_unique_mode(&mut target, UniqueMode::Rares);

    let expected = SlotItem {
        rarity: Rarity::Rare,
        name: "Upgrade Search".to_owned(),
        explicits: Vec::new(),
        ..belt(Rarity::Unique)
    };
    assert_eq!(target, expected);
}

#[test]
fn rares_mode_item_text_names_its_base_on_its_own_line() {
    let mut target = belt(Rarity::Unique);

    apply_unique_mode(&mut target, UniqueMode::Rares);

    let text = super::super::mod_weights::slot_item_text(&target);
    let head: Vec<&str> = text.lines().take(3).collect();
    assert_eq!(head, ["Rarity: Rare", "Upgrade Search", "Heavy Belt"]);
}

#[test]
fn copies_mode_leaves_a_unique_unchanged() {
    let mut target = belt(Rarity::Unique);

    apply_unique_mode(&mut target, UniqueMode::Copies);

    assert_eq!(target, belt(Rarity::Unique));
}

#[test]
fn rares_mode_leaves_a_rare_unchanged() {
    let mut target = belt(Rarity::Rare);

    apply_unique_mode(&mut target, UniqueMode::Rares);

    assert_eq!(target, belt(Rarity::Rare));
}

#[test]
fn rares_mode_drops_the_skill_a_unique_amulet_grants() {
    let mut target = SlotItem {
        item_type: "Amulet".to_owned(),
        implicits: vec![
            "20% increased Stun Threshold".to_owned(),
            "Grants Skill: Level 20 Lightning Bolt".to_owned(),
        ],
        ..belt(Rarity::Unique)
    };

    apply_unique_mode(&mut target, UniqueMode::Rares);

    assert_eq!(target.implicits, ["20% increased Stun Threshold"]);
}
