#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use poe2_upgrades::pob::{PobPaths, PobWorker};
use std::path::Path;

fn main() -> Result<(), tauri::Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    tauri::Builder::default()
        .manage(PobWorker::spawn(PobPaths::in_project(&root)))
        .invoke_handler(tauri::generate_handler![commands::calculate])
        .run(tauri::generate_context!())
}
