use poe2_upgrades::build::{BuildXml, ItemText, decode_export_code, parse_item_text};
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

fn fixture_ring() -> ItemText {
    parse_item_text(&fs::read_to_string(root().join("tests/fixtures/ring.txt")).unwrap()).unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn ring_from_fixture_is_tried_in_ring_1_and_ring_2() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();

    let trial = pob.try_item(&fixture_build(), &fixture_ring()).unwrap();

    let slots: Vec<(&str, Option<&str>)> = trial
        .slots
        .iter()
        .map(|s| (s.slot.as_str(), s.replacing.as_deref()))
        .collect();
    assert_eq!(
        slots,
        [
            ("Ring 1", Some("Apocalypse Twirl, Sapphire Ring")),
            ("Ring 2", Some("Kraken Loop, Ruby Ring"))
        ]
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn ring_trial_before_stats_match_the_build() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();

    let trial = pob.try_item(&fixture_build(), &fixture_ring()).unwrap();

    assert_eq!(trial.before, pob.calc(&fixture_build()).unwrap());
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn ring_in_ring_2_swaps_kraken_loop_resists_for_the_new_ring() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();

    let trial = pob.try_item(&fixture_build(), &fixture_ring()).unwrap();

    let s = &trial.slots[1].stats;
    let numbers = (s.life, s.fire_res, s.cold_res, s.lightning_res, s.chaos_res);
    assert_eq!(numbers, (613.0, 17.0, 11.0, -4.0, 0.0));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn trial_leaves_the_build_as_it_was() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();
    pob.try_item(&fixture_build(), &fixture_ring()).unwrap();

    let stats = pob.calc(&fixture_build()).unwrap();

    assert_eq!(stats.life, 591.0);
    assert!(
        (stats.combined_dps - 1687.99).abs() < 0.01,
        "dps was {}",
        stats.combined_dps
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn text_that_is_not_an_item_is_an_unreadable_item() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();

    let result = pob.try_item(&fixture_build(), &parse_item_text("hello").unwrap());

    assert!(
        matches!(&result, Err(PobError::UnreadableItem)),
        "got {result:?}"
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn the_ring_already_in_ring_2_changes_nothing_there() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();
    let kraken = fs::read_to_string(root().join("tests/fixtures/kraken_loop.txt")).unwrap();

    let trial = pob
        .try_item(&fixture_build(), &parse_item_text(&kraken).unwrap())
        .unwrap();

    assert_eq!(trial.slots[1].stats, trial.before);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn scholars_raiment_is_tried_in_body_armour() {
    let mut pob = PobProcess::start(&PobPaths::in_project(root())).unwrap();
    let chest = "Rarity: Rare\nGale Shroud\nScholar's Raiment\n--------\n+80 to maximum Life";

    let trial = pob
        .try_item(&fixture_build(), &parse_item_text(chest).unwrap())
        .unwrap();

    let slots: Vec<&str> = trial.slots.iter().map(|s| s.slot.as_str()).collect();
    assert_eq!(slots, ["Body Armour"]);
}
