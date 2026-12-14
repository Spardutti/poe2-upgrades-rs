use poe2_upgrades::build::decode_export_code;
use poe2_upgrades::gear::{Gap, GapJob, pair_gear, slot_gaps};
use poe2_upgrades::pob::{GearSlot, PobPaths, PobProcess, PobWorker};
use std::fs;
use std::path::Path;

fn fixture_gear() -> Vec<GearSlot> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    PobProcess::start(&PobPaths::in_project(root))
        .unwrap()
        .gear(&decode_export_code(&code).unwrap())
        .unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_gear_lists_ring_1_swap_weapon_and_locked_charms() {
    let gear = fixture_gear();

    let read: Vec<(&str, Option<&str>, bool)> = gear
        .iter()
        .map(|slot| {
            let name = slot.item.as_ref().map(|item| item.name.as_str());
            (slot.slot.as_str(), name, slot.locked)
        })
        .filter(|(slot, ..)| ["Weapon 1 Swap", "Ring 1", "Charm 2", "Charm 3"].contains(slot))
        .collect();
    let expected = [
        ("Weapon 1 Swap", Some("Morbid Branch"), false),
        ("Ring 1", Some("Apocalypse Twirl"), false),
        ("Charm 2", None, false),
        ("Charm 3", None, true),
    ];
    assert_eq!(read, expected);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn fixture_build_with_no_allocated_socket_has_17_slots_and_no_jewels() {
    let gear = fixture_gear();

    assert_eq!(gear.len(), 17);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn the_fixture_against_itself_scores_every_slot_within_1_pct() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = fs::read_to_string(root.join("tests/fixtures/build.txt")).unwrap();
    let build = decode_export_code(&code).unwrap();
    let worker = PobWorker::spawn(PobPaths::in_project(root));
    let gear = worker.gear(build.clone()).recv().unwrap().unwrap();

    let gaps = slot_gaps(
        &worker,
        GapJob {
            current: &build,
            pairs: pair_gear(gear.clone(), gear),
        },
        |_, _| {},
    );

    let read: Vec<(String, String)> = gaps
        .iter()
        .filter_map(|slot| match &slot.gap {
            Gap::Gain { gain } if gain.dps_pct.abs() < 1.0 && gain.ehp_pct.abs() < 1.0 => None,
            Gap::Unplaced { .. } | Gap::NothingThere => None,
            other => Some((slot.pair.slot.clone(), format!("{other:?}"))),
        })
        .collect();
    assert_eq!(read, Vec::<(String, String)>::new());
}
