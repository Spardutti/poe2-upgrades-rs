use poe2_upgrades::build::{decode_export_code, parse_item_text};
use poe2_upgrades::pob::{PobPaths, PobProcess, PobWorker, SlotItem};
use poe2_upgrades::trade::{StatIndex, WeighJob, Weighed, weigh_mods};
use std::path::Path;

const PROJECTILE_LEVELS: &str = "+2 to Level of all Projectile Skills";

fn paths() -> PobPaths {
    PobPaths::in_project(Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn mods_of(base: &str) -> Vec<String> {
    let item = parse_item_text(&format!("Rarity: Rare\nGale Loop\n{base}")).unwrap();
    let mut pob = PobProcess::start(&paths()).unwrap();
    pob.slot_mods(&item).unwrap()
}

#[track_caller]
fn assert_lists(base: &str, wanted: &[&str]) {
    let mods = mods_of(base);
    for line in wanted {
        assert!(mods.iter().any(|found| found == line), "{line}: {mods:?}");
    }
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_sirenscale_gloves_list_2_projectile_levels_beside_40_projectile_damage() {
    assert_lists(
        "Sirenscale Gloves",
        &[PROJECTILE_LEVELS, "40% increased Projectile Damage"],
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_gloves_still_list_their_normal_45_fire_res() {
    assert_lists("Sirenscale Gloves", &["+45% to Fire Resistance"]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_sekhema_sandals_list_30_cooldown_recovery() {
    assert_lists("Sekhema Sandals", &["30% increased Cooldown Recovery Rate"]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_a_reaping_staff_lists_20_cold_modifier_magnitudes() {
    assert_lists(
        "Reaping Staff",
        &["20% increased Explicit Cold Modifier magnitudes"],
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_an_enlightened_robe_lists_15_max_life() {
    assert_lists("Enlightened Robe", &["15% increased maximum Life"]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_an_ancestral_tiara_lists_12_max_rage() {
    assert_lists("Ancestral Tiara", &["+12 to Maximum Rage"]);
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_a_ring_lists_no_projectile_levels() {
    let mods = mods_of("Sapphire Ring");

    assert!(!mods.iter().any(|m| m == PROJECTILE_LEVELS), "{mods:?}");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r2_projectile_levels_on_gloves_weigh_above_0_for_a_spark_build() {
    let worker = PobWorker::spawn(paths());
    let current = decode_export_code(include_str!("fixtures/build.txt")).unwrap();
    let gloves: SlotItem = worker
        .plain_item(current.clone(), "Gloves".to_owned())
        .recv()
        .unwrap()
        .unwrap()
        .unwrap();
    let job = WeighJob {
        current: &current,
        slot: "Gloves",
        target: &gloves,
    };
    let stats = StatIndex::from_json(r#"{"result":[]}"#).unwrap();

    let Weighed::Complete(weights) = weigh_mods(&worker, &stats, &job) else {
        panic!("Path of Building failed");
    };

    let weights = serde_json::to_value(&weights).unwrap();
    assert!(
        weights[PROJECTILE_LEVELS].as_f64().unwrap() > 0.0,
        "{weights}"
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_sekhema_sandals_list_25_reduced_slowing_potency() {
    assert_lists(
        "Sekhema Sandals",
        &[
            "32% increased Movement Speed",
            "25% reduced Slowing Potency of Debuffs on You",
        ],
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_an_enlightened_robe_lists_189_life_from_the_life_mana_mod() {
    assert_lists(
        "Enlightened Robe",
        &["+189 to maximum Life", "+189 to maximum Mana"],
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r2_gloves_list_slower_leech_beside_faster_leech() {
    assert_lists(
        "Sirenscale Gloves",
        &["Leech Life 25% slower", "Leech Life 25% faster"],
    );
}
