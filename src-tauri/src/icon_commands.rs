use crate::login_commands::session_of;
use crate::trade_commands::TradeState;
use poe2_upgrades::trade::{IconQuery, TradeClient, find_icon_url, icon_path};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

const ICON_LEAGUE: &str = "Standard";

/// A listing's own icon URL, or an item to look up on the trade site.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IconRequest {
    Url {
        url: String,
    },
    Item {
        name: String,
        base: String,
        unique: bool,
    },
}

/// The picture's path under the app data folder, downloaded once; None when the site has none.
#[tauri::command]
pub async fn item_icon(
    request: IconRequest,
    app: AppHandle,
    state: State<'_, TradeState>,
) -> Result<Option<String>, String> {
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("icons");
    let client = state
        .client()
        .with_session(session_of(&app))
        .in_background();
    tauri::async_runtime::spawn_blocking(move || cached_icon(&client, &folder, &request))
        .await
        .map_err(|_| "the icon download stopped".to_owned())?
        .map(|path| path.map(|p| p.to_string_lossy().into_owned()))
}

/// Currency id to picture URL, for the price lines.
#[tauri::command]
pub async fn currency_icons(
    state: State<'_, TradeState>,
) -> Result<HashMap<String, String>, String> {
    let client = state.client();
    tauri::async_runtime::spawn_blocking(move || client.currency_icons().map_err(|e| e.to_string()))
        .await
        .map_err(|_| "the currency list download stopped".to_owned())?
}

fn cached_icon(
    client: &TradeClient,
    folder: &Path,
    request: &IconRequest,
) -> Result<Option<PathBuf>, String> {
    let path = icon_path(folder, &cache_key(request));
    if path.exists() {
        return Ok(Some(path));
    }
    let Some(url) = icon_url(client, request)? else {
        return Ok(None);
    };
    let bytes = client.icon_bytes(&url).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn icon_url(client: &TradeClient, request: &IconRequest) -> Result<Option<String>, String> {
    match request {
        IconRequest::Url { url } => Ok(Some(url.clone())),
        IconRequest::Item { name, base, unique } => {
            let query = IconQuery {
                league: ICON_LEAGUE.to_owned(),
                name: name.clone(),
                base: base.clone(),
                unique: *unique,
            };
            find_icon_url(client, &query).map_err(|e| e.to_string())
        }
    }
}

fn cache_key(request: &IconRequest) -> String {
    match request {
        IconRequest::Url { url } => url.clone(),
        IconRequest::Item {
            name, unique: true, ..
        } => format!("unique:{name}"),
        IconRequest::Item { base, .. } => format!("base:{base}"),
    }
}
