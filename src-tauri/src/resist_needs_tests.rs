use super::*;
use poe2_upgrades::pob::PobPaths;
use std::path::Path;

fn ring_form(keep_resists: bool) -> TradeForm {
    TradeForm {
        current_code: String::new(),
        target_code: String::new(),
        slot: "Ring 1".to_owned(),
        target_slot: None,
        target_item_set: None,
        league: "Standard".to_owned(),
        budget: None,
        currency: Currency::Divine,
        sellers: Sellers::All,
        keep_move_speed: true,
        keep_resists,
        keep_skills: true,
        base: BaseMode::Similar,
        unique_mode: UniqueMode::Rares,
        base_override: None,
        resist_penalty: None,
        must_have: Vec::new(),
        avoid: Vec::new(),
        spirit_needed: None,
        ignore_equipped: false,
    }
}

/// No Path of Building at this path, so any calculation is an error.
fn read_needs(keep_resists: bool) -> Result<ResistNeeds, String> {
    let current = decode_export_code(include_str!("../../tests/fixtures/build.txt")).unwrap();
    let worker = PobWorker::spawn(PobPaths::in_project(Path::new("no-path-of-building")));
    tauri::async_runtime::block_on(resist_needs_for(
        &ring_form(keep_resists),
        &current,
        &worker,
    ))
}

#[test]
fn r3_keep_resists_false_asks_listings_for_no_resistance() {
    assert_eq!(read_needs(false), Ok(ResistNeeds::default()));
}

#[test]
fn r3_keep_resists_true_works_out_the_needs_in_path_of_building() {
    assert!(read_needs(true).unwrap_err().starts_with("your build: "));
}
