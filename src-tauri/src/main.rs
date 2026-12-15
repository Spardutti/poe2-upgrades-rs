#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod character_commands;
mod commands;
mod icon_commands;
mod login_commands;
mod trade_commands;
mod trade_form;
mod trade_report;

use poe2_upgrades::pob::{PobPaths, PobWorker};
use std::path::{Path, PathBuf};
use trade_commands::TradeState;

/// A Windows install keeps PoB next to the exe; every other build reads the source tree.
fn pob_root() -> std::io::Result<PathBuf> {
    if cfg!(all(windows, not(debug_assertions))) {
        let exe = std::env::current_exe()?;
        return Ok(exe.parent().map(Path::to_path_buf).unwrap_or_default());
    }
    Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
}

fn main() -> Result<(), tauri::Error> {
    let root = pob_root()?;
    let trade = TradeState::new();
    let preload = trade.clone();
    std::thread::spawn(move || preload.stats());
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(PobWorker::spawn(PobPaths::in_project(&root)))
        .manage(trade)
        .invoke_handler(tauri::generate_handler![
            commands::summarize_build,
            character_commands::target_variants,
            character_commands::compare_gear,
            icon_commands::item_icon,
            icon_commands::currency_icons,
            login_commands::open_login,
            trade_commands::login_status,
            trade_commands::trade_leagues,
            trade_commands::search_trade,
            trade_commands::visit_hideout,
        ])
        .run(tauri::generate_context!())
}
