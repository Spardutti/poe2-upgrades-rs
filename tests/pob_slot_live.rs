use poe2_upgrades::build::{BuildXml, decode_export_code};
use poe2_upgrades::pob::{PobError, PobPaths, PobProcess};
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_build() -> BuildXml {
    decode_export_code(&fs::read_to_string(root().join("tests/fixtures/build.txt")).unwrap())
        .unwrap()
}

fn start() -> PobProcess {
    PobProcess::start(&PobPaths::in_project(root())).unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_ring_1_holds_apocalypse_twirl() {
    let item = start()
        .slot_item(&fixture_build(), "Ring 1")
        .unwrap()
        .unwrap();

    assert_eq!(
        (item.name.as_str(), item.item_type.as_str()),
        ("Apocalypse Twirl", "Ring")
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_empty_slot_gives_none() {
    let item = start().slot_item(&fixture_build(), "Weapon 2").unwrap();

    assert!(item.is_none());
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_reports_ehp_spirit_and_missing_res() {
    let stats = start().calc(&fixture_build()).unwrap();

    let read = (
        stats.total_ehp.round(),
        stats.spirit_unreserved,
        stats.missing_fire_res,
        stats.missing_chaos_res,
        stats.chaos_immune,
    );
    assert_eq!(read, (619.0, -59.0, 68.0, 75.0, false));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn unknown_slot_name_is_a_pob_error() {
    let result = start().slot_item(&fixture_build(), "Nope");

    assert!(
        matches!(result, Err(PobError::Pob(message)) if message == "the build has no slot named Nope")
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_ring_1_lists_ruby_ring_at_level_8() {
    let item = start()
        .slot_item(&fixture_build(), "Ring 1")
        .unwrap()
        .unwrap();

    let ruby = item
        .same_kind_bases
        .iter()
        .find(|base| base.name == "Ruby Ring");
    assert_eq!(
        ruby.map(|base| base.level),
        Some(8),
        "{:?}",
        item.same_kind_bases
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_ring_1_leaves_out_unbuyable_golden_hoop() {
    let item = start()
        .slot_item(&fixture_build(), "Ring 1")
        .unwrap()
        .unwrap();

    let names: Vec<&str> = item
        .same_kind_bases
        .iter()
        .map(|base| base.name.as_str())
        .collect();
    assert!(!names.contains(&"Golden Hoop"), "{names:?}");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_body_armour_reports_defences_and_requirements() {
    let item = start()
        .slot_item(&fixture_build(), "Body Armour")
        .unwrap()
        .unwrap();

    let read = (
        item.name.as_str(),
        item.item_level,
        item.defences.energy_shield,
        item.requirements.level,
        item.requirements.int,
    );
    assert_eq!(read, ("Chimeric Ward", Some(17), 63.0, 13, 11));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_reports_mana_evasion_armour_and_speed() {
    let stats = start().calc(&fixture_build()).unwrap();

    let read = (
        stats.mana,
        stats.evasion,
        stats.armour,
        stats.movement_speed_mod,
    );
    assert_eq!(read, (381.0, 120.0, 0.0, 1.067));
}
