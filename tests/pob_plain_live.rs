use poe2_upgrades::build::decode_export_code;
use poe2_upgrades::pob::{PobPaths, PobProcess, Rarity, SlotItem};
use std::path::Path;

fn plain(slot: &str) -> Option<SlotItem> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    PobProcess::start(&PobPaths::in_project(root))
        .unwrap()
        .plain_item(&decode_export_code(&code).unwrap(), slot)
        .unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_body_armour_for_a_28_str_21_dex_68_int_build_is_an_es_robe_it_can_wear() {
    let robe = plain("Body Armour").unwrap();

    assert_eq!(
        (robe.rarity, robe.sub_type.as_deref(), robe.explicits.len()),
        (Rarity::Rare, Some("Energy Shield"), 0)
    );
    assert!(robe.requirements.int <= 68, "{robe:?}");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_belt_is_a_belt() {
    assert_eq!(plain("Belt").unwrap().item_type, "Belt");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_jewel_is_a_diamond() {
    assert_eq!(plain("Jewel 1").unwrap().base, "Diamond");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_item_for_weapon_2_is_none() {
    assert_eq!(plain("Weapon 2"), None);
}
