use poe2_upgrades::build::parse_item_text;
use poe2_upgrades::pob::{PobPaths, PobProcess};
use std::path::Path;

fn ring_mods(text: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pob = PobProcess::start(&PobPaths::in_project(root)).unwrap();
    pob.slot_mods(&parse_item_text(text).unwrap()).unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn a_rare_ring_rolls_fire_res_and_life_at_their_top_tier_roll() {
    let mods = ring_mods("Rarity: Rare\nGale Loop\nSapphire Ring");

    assert!(
        mods.contains(&"+45% to Fire Resistance".to_owned()),
        "{mods:?}"
    );
    assert!(
        mods.contains(&"+139 to maximum Life".to_owned()),
        "{mods:?}"
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn a_ring_cannot_roll_armour() {
    let mods = ring_mods("Rarity: Rare\nGale Loop\nSapphire Ring");

    assert!(mods.iter().all(|line| !line.contains("Armour")), "{mods:?}");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn an_unknown_base_has_no_mods() {
    assert_eq!(
        ring_mods("Rarity: Rare\nGale Loop\nNo Such Ring"),
        Vec::<String>::new()
    );
}
