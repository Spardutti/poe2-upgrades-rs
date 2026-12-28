use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use poe2_upgrades::build::{BuildXml, character_level, decode_export_code};
use poe2_upgrades::pob::{PobPaths, PobProcess, Rarity, SlotItem};
use std::io::Write;
use std::path::Path;

fn fixture() -> BuildXml {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    decode_export_code(&code).unwrap()
}

fn plain_for(build: &BuildXml, slot: &str) -> Option<SlotItem> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    PobProcess::start(&PobPaths::in_project(root))
        .unwrap()
        .plain_item(build, slot)
        .unwrap()
}

fn plain(slot: &str) -> Option<SlotItem> {
    plain_for(&fixture(), slot)
}

fn fixture_at_level_60(mods: &str) -> BuildXml {
    let level = character_level(&fixture()).unwrap();
    let xml = fixture()
        .as_str()
        .replacen(&format!("level=\"{level}\""), "level=\"60\"", 1);
    let input = format!("title=\"Default\"><CustomModifierBlock>{mods}</CustomModifierBlock>");
    let xml = xml.replacen("title=\"Default\">", &input, 1);
    let mut zipped = ZlibEncoder::new(Vec::new(), Compression::default());
    zipped.write_all(xml.as_bytes()).unwrap();
    decode_export_code(&URL_SAFE.encode(zipped.finish().unwrap())).unwrap()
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

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_amulet_at_level_60_is_not_the_absent_amulet_with_fewer_mods() {
    let amulet = plain_for(&fixture_at_level_60(""), "Amulet").unwrap();

    assert_eq!(
        (amulet.item_type.as_str(), amulet.base.as_str()),
        ("Amulet", "Corona Amulet")
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r5_plain_armour_for_an_es_build_with_200_of_every_attribute_is_all_es() {
    let build = fixture_at_level_60("+200 to all Attributes");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let stats = PobProcess::start(&PobPaths::in_project(root))
        .unwrap()
        .calc(&build)
        .unwrap();
    assert!(stats.attributes.str >= 200, "{:?}", stats.attributes);

    let kinds = ["Helmet", "Body Armour", "Gloves", "Boots"]
        .map(|slot| plain_for(&build, slot).unwrap().sub_type.unwrap());

    assert_eq!(kinds, ["Energy Shield"; 4]);
}
