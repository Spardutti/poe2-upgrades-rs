use super::*;

fn item(name: &str, rarity: Rarity) -> SlotItem {
    SlotItem {
        rarity,
        explicits: vec!["+40 to maximum Life".to_owned()],
        ..SlotItem::for_test(name)
    }
}

fn rare(name: &str) -> Option<SlotItem> {
    Some(item(name, Rarity::Rare))
}

fn unique(name: &str) -> Option<SlotItem> {
    Some(item(name, Rarity::Unique))
}

fn start(
    worn: Option<SlotItem>,
    target: Option<SlotItem>,
    slot: &str,
    mode: UniqueMode,
) -> Option<SlotItem> {
    start_item(SlotItems { worn, target }, slot, mode)
}

#[test]
fn r1_worn_soul_salvation_and_target_doom_shell_start_from_soul_salvation() {
    let found = start(
        rare("Soul Salvation"),
        rare("Doom Shell"),
        "Body Armour",
        UniqueMode::Copies,
    );

    assert_eq!(found, rare("Soul Salvation"));
}

#[test]
fn r6_target_unique_ingenuity_in_copies_mode_starts_from_ingenuity() {
    let found = start(
        rare("Doom Buckle"),
        unique("Ingenuity"),
        "Belt",
        UniqueMode::Copies,
    );

    assert_eq!(found, unique("Ingenuity"));
}

#[test]
fn r6_target_unique_ingenuity_in_rares_mode_starts_from_the_worn_doom_buckle() {
    let found = start(
        rare("Doom Buckle"),
        unique("Ingenuity"),
        "Belt",
        UniqueMode::Rares,
    );

    assert_eq!(found, rare("Doom Buckle"));
}

#[test]
fn r6_worn_unique_headhunter_starts_from_a_blank_rare_of_its_base() {
    let found = start(unique("Headhunter"), None, "Belt", UniqueMode::Copies).unwrap();

    assert_eq!(
        (found.rarity, found.base.as_str(), found.explicits.len()),
        (Rarity::Rare, "Topaz Ring", 0)
    );
}

#[test]
fn r5_empty_amulet_slot_and_target_phoenix_idol_start_from_phoenix_idol() {
    let found = start(None, rare("Phoenix Idol"), "Amulet", UniqueMode::Copies);

    assert_eq!(found, rare("Phoenix Idol"));
}

#[test]
fn r5_both_slots_empty_give_none() {
    assert_eq!(start(None, None, "Belt", UniqueMode::Copies), None);
}

#[test]
fn r7_weapon_1_swap_starts_from_the_target_staff_not_the_worn_one() {
    let found = start(
        rare("Chiming Staff"),
        rare("Grim Goad"),
        "Weapon 1 Swap",
        UniqueMode::Copies,
    );

    assert_eq!(found, rare("Grim Goad"));
}
