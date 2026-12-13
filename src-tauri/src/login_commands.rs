use poe2_upgrades::trade::Session;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const LOGIN_CLOSED_EVENT: &str = "login-window-closed";
const SITE: &str = "https://www.pathofexile.com";
const LOGIN_WINDOW: &str = "login";

/// Opens pathofexile.com/login in its own window; closing it emits LOGIN_CLOSED_EVENT.
#[tauri::command]
pub async fn open_login(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LOGIN_WINDOW) {
        return window.set_focus().map_err(|e| e.to_string());
    }
    let url = format!("{SITE}/login")
        .parse()
        .map_err(|_| "bad login url")?;
    let window = WebviewWindowBuilder::new(&app, LOGIN_WINDOW, WebviewUrl::External(url))
        .title("Log in to pathofexile.com")
        .inner_size(900.0, 800.0)
        .build()
        .map_err(|e| e.to_string())?;
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = app.emit(LOGIN_CLOSED_EVENT, ());
        }
    });
    Ok(())
}

/// The POESESSID the app's webviews hold for pathofexile.com, if any.
pub(crate) fn session_of(app: &AppHandle) -> Option<Session> {
    let window = app.get_webview_window("main")?;
    let cookies = window.cookies_for_url(SITE.parse().ok()?).ok()?;
    cookies
        .iter()
        .find(|cookie| cookie.name() == "POESESSID")
        .and_then(|cookie| Session::new(cookie.value()))
}
