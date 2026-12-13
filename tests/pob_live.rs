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
