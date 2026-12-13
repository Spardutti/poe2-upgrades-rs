use poe2_upgrades::build::{BuildXml, ResistPenalty, decode_export_code, parse_item_text};
use poe2_upgrades::pob::{BuildStats, PobPaths, PobProcess};
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_build(penalty: Option<ResistPenalty>) -> BuildXml {
    decode_export_code(&fs::read_to_string(root().join("tests/fixtures/build.txt")).unwrap())
        .unwrap()
        .with_resist_penalty(penalty)
}

fn elemental(stats: &BuildStats) -> (f64, f64, f64) {
    (stats.fire_res, stats.cold_res, stats.lightning_res)
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn act1_penalty_lifts_fixture_resists_by_60() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();

    let stats = pob.calc(&fixture_build(Some(ResistPenalty::Act1))).unwrap();

    assert_eq!(elemental(&stats), (67.0, 54.0, 36.0));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn no_penalty_keeps_the_builds_own_endgame_resists() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();
    pob.calc(&fixture_build(Some(ResistPenalty::Act1))).unwrap();

    let stats = pob.calc(&fixture_build(None)).unwrap();

    assert_eq!(elemental(&stats), (7.0, -6.0, -24.0));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn act1_penalty_holds_in_the_item_trial() {
    let ring = fs::read_to_string(root().join("tests/fixtures/ring.txt")).unwrap();
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();
    let endgame = pob
        .try_item(&fixture_build(None), &parse_item_text(&ring).unwrap())
        .unwrap();

    let act1 = pob
        .try_item(
            &fixture_build(Some(ResistPenalty::Act1)),
            &parse_item_text(&ring).unwrap(),
        )
        .unwrap();

    assert_eq!(elemental(&act1.before), (67.0, 54.0, 36.0));
    assert_eq!(
        act1.slots[0].stats.cold_res - endgame.slots[0].stats.cold_res,
        60.0
    );
}
