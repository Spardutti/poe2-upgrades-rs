use poe2_upgrades::build::decode_export_code;
use poe2_upgrades::pob::{PobPaths, PobProcess};
use std::path::Path;

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn real_pob_calculates_fixture_build() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    let xml = decode_export_code(&code).unwrap();
    let mut pob = PobProcess::start(&PobPaths::in_project(root)).unwrap();

    let stats = pob.calc(&xml).unwrap();

    let resists = (
        stats.life,
        stats.fire_res,
        stats.cold_res,
        stats.lightning_res,
        stats.chaos_res,
    );
    assert_eq!(resists, (591.0, 7.0, -6.0, -24.0, 0.0));
    assert!(
        (stats.combined_dps - 1550.75).abs() < 0.01,
        "dps was {}",
        stats.combined_dps
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn real_pob_reports_fixture_build_attributes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    let xml = decode_export_code(&code).unwrap();
    let mut pob = PobProcess::start(&PobPaths::in_project(root)).unwrap();

    let attributes = pob.calc(&xml).unwrap().attributes;

    let expected = poe2_upgrades::pob::Attributes {
        str: 28,
        dex: 21,
        int: 68,
        req_str: 5,
        req_dex: 14,
        req_int: 65,
    };
    assert_eq!(attributes, expected);
}
