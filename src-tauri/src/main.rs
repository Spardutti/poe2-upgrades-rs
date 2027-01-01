#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod character_commands;
mod commands;
mod goal_commands;
mod icon_commands;
mod login_commands;
mod must_have_commands;
mod spirit_commands;
mod trade_commands;
mod trade_form;
mod trade_report;
mod trade_scoring;
mod wear_commands;
mod worn_item;

use poe2_upgrades::pob::{PobPaths, PobWorker};
use trade_commands::TradeState;

fn main() -> Result<(), tauri::Error> {
    let pob_paths = PobPaths::for_this_build()?;
    let trade = TradeState::new();
    let preload = trade.clone();
    std::thread::spawn(move || preload.stats());
    let mut app = tauri::Builder::default();
    if cfg!(not(debug_assertions)) {
        app = app.plugin(tauri_plugin_window_state::Builder::default().build());
    }
    app.manage(PobWorker::spawn(pob_paths))
        .manage(trade)
        .invoke_handler(tauri::generate_handler![
            commands::summarize_build,
            character_commands::target_variants,
            character_commands::compare_gear,
            goal_commands::goal_mods,
            goal_commands::goal_search,
            icon_commands::item_icon,
            icon_commands::currency_icons,
            login_commands::open_login,
            must_have_commands::must_have_options,
            spirit_commands::spirit_gap,
            trade_commands::login_status,
            trade_commands::trade_leagues,
            trade_commands::search_trade,
            trade_commands::visit_hideout,
            wear_commands::wear_item,
        ])
        .run(tauri::generate_context!())
}
