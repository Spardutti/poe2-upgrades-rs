use poe2_upgrades::build::{decode_export_code, encode_export_code, parse_item_text};
use poe2_upgrades::gear;
use poe2_upgrades::pob::PobWorker;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize)]
pub struct WearForm {
    pub code: String,
    pub slot: String,
    pub item_text: String,
}

#[tauri::command]
pub async fn wear_item(form: WearForm, app: AppHandle) -> Result<String, String> {
    let xml = decode_export_code(&form.code).map_err(|e| format!("your build: {e}"))?;
    let item = parse_item_text(&form.item_text).map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        gear::wear_item(&app.state::<PobWorker>(), xml, &form.slot, item)
            .map(|worn| encode_export_code(&worn))
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "putting the item on stopped".to_owned())?
}
