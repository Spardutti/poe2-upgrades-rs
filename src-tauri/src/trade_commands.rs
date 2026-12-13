use crate::commands::wait;
use poe2_upgrades::build::{BuildXml, decode_export_code};
use poe2_upgrades::pob::PobWorker;
use poe2_upgrades::trade::{
    Budget, Currency, League, Progress, ScoreJob, SearchRequest, Sellers, Session, StatIndex,
    TradeClient, TradeReport, build_board, run_search, score_listings,
};
use serde::Deserialize;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const LOGIN_CLOSED_EVENT: &str = "login-window-closed";
const SITE: &str = "https://www.pathofexile.com";
const LOGIN_WINDOW: &str = "login";

/// The shared trade client and the mod list, downloaded at start and again on demand if that failed.
#[derive(Debug, Clone)]
pub struct TradeState {
    client: TradeClient,
    stats: Arc<Mutex<Option<Arc<StatIndex>>>>,
}

impl TradeState {
    pub fn new() -> Self {
        Self {
            client: TradeClient::anonymous(),
            stats: Arc::new(Mutex::new(None)),
        }
    }

    /// Never holds the lock across the download.
    pub fn stats(&self) -> Result<Arc<StatIndex>, String> {
        if let Some(index) = self.cached_stats() {
            return Ok(index);
        }
        let json = self.client.stats_json().map_err(|e| e.to_string())?;
        let index = Arc::new(StatIndex::from_json(&json).map_err(|e| e.to_string())?);
        *self.stats.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&index));
        Ok(index)
    }

    fn cached_stats(&self) -> Option<Arc<StatIndex>> {
        self.stats
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[derive(Debug, Deserialize)]
pub struct TradeForm {
    pub current_code: String,
    pub target_code: String,
    pub slot: String,
    pub league: String,
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
}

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

#[tauri::command]
pub async fn login_status(app: AppHandle, state: State<'_, TradeState>) -> Result<bool, String> {
    let Some(session) = session_of(&app) else {
        return Ok(false);
    };
    let client = state.client.with_session(Some(session));
    blocking(move || client.logged_in().map_err(|e| e.to_string())).await
}

#[tauri::command]
pub async fn trade_leagues(state: State<'_, TradeState>) -> Result<Vec<League>, String> {
    let client = state.client.clone();
    blocking(move || client.leagues().map_err(|e| e.to_string())).await
}

/// Reads the target's item in form.slot with PoB, searches the trade site for lookalikes,
/// then scores each listing in the current build.
#[tauri::command]
pub async fn search_trade(
    form: TradeForm,
    on_progress: Channel<Progress>,
    app: AppHandle,
    worker: State<'_, PobWorker>,
    state: State<'_, TradeState>,
) -> Result<TradeReport, String> {
    let (current, request) = read_form(&form, &worker).await?;
    let client = state.client.with_session(session_of(&app));
    let state = state.inner().clone();
    blocking(move || {
        let stats = state.stats()?;
        let found = run_search(&client, &stats, &request).map_err(|e| e.to_string())?;
        let rates = client.ninja_rates(&request.league).ok();
        let job = ScoreJob {
            current: &current,
            slot: &form.slot,
            listings: found.listings,
        };
        let scores = score_listings(&app.state::<PobWorker>(), job, |progress| {
            let _ = on_progress.send(progress);
        });
        Ok(TradeReport {
            total: found.total,
            sort: found.sort,
            skipped_mods: found.skipped_mods,
            wait_secs: found.wait_secs,
            board: build_board(scores, rates.as_ref(), form.currency),
        })
    })
    .await
}

/// Both build codes decoded and the target's item read from form.slot; a bad budget fails first.
async fn read_form(
    form: &TradeForm,
    worker: &PobWorker,
) -> Result<(BuildXml, SearchRequest), String> {
    if form
        .budget
        .is_some_and(|b| !(b.max.is_finite() && b.max > 0.0))
    {
        return Err("the max spend must be a number above 0".to_owned());
    }
    let current = decode_export_code(&form.current_code).map_err(|e| format!("your build: {e}"))?;
    let xml = decode_export_code(&form.target_code).map_err(|e| format!("target build: {e}"))?;
    let target = wait(worker.slot_item(xml, form.slot.clone()))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("the target build has nothing in {}", form.slot))?;
    let request = SearchRequest {
        league: form.league.clone(),
        target,
        budget: form.budget,
        sellers: form.sellers,
    };
    Ok((current, request))
}

/// The POESESSID the app's webviews hold for pathofexile.com, if any.
fn session_of(app: &AppHandle) -> Option<Session> {
    let window = app.get_webview_window("main")?;
    let cookies = window.cookies_for_url(SITE.parse().ok()?).ok()?;
    cookies
        .iter()
        .find(|cookie| cookie.name() == "POESESSID")
        .and_then(|cookie| Session::new(cookie.value()))
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "the trade worker stopped".to_owned())?
}
