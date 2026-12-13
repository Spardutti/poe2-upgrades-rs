use crate::commands::wait;
use crate::login_commands::session_of;
use poe2_upgrades::build::{BuildXml, character_level, decode_export_code};
use poe2_upgrades::pob::PobWorker;
use poe2_upgrades::trade::{
    Budget, Currency, League, Progress, ScoreJob, SearchRequest, Sellers, StatIndex, TradeClient,
    TradeReport, build_board, item_move_speed, run_search, score_listings, visit_hideout as travel,
};
use serde::Deserialize;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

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
    pub keep_move_speed: bool,
    pub same_base: bool,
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
    let (current, mut request) = read_form(&form, &worker).await?;
    let your_speed = boots_speed(&form, &current, &worker).await?;
    request.min_move_speed = your_speed.filter(|speed| form.keep_move_speed && *speed > 0.0);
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
            your_speed,
        };
        let scores = score_listings(&app.state::<PobWorker>(), job, |progress| {
            let _ = on_progress.send(progress);
        });
        Ok(TradeReport {
            query_id: found.query_id,
            total: found.total,
            sort: found.sort,
            skipped_mods: found.skipped_mods,
            wait_secs: found.wait_secs,
            board: build_board(scores, rates.as_ref(), form.currency),
        })
    })
    .await
}

/// Sends the player to the seller's hideout; fails when logged out.
#[tauri::command]
pub async fn visit_hideout(
    listing_id: String,
    query_id: String,
    app: AppHandle,
    state: State<'_, TradeState>,
) -> Result<(), String> {
    let session = session_of(&app).ok_or("log in to pathofexile.com first")?;
    let client = state.client.with_session(Some(session));
    blocking(move || travel(&client, &listing_id, &query_id).map_err(|e| e.to_string())).await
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
        max_level: character_level(&current),
        min_move_speed: None,
        same_base: form.same_base,
    };
    Ok((current, request))
}

/// Your boots' movement speed when searching boots; empty boots count as 0.
async fn boots_speed(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<f64>, String> {
    if form.slot != "Boots" {
        return Ok(None);
    }
    let boots = wait(worker.slot_item(current.clone(), form.slot.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(Some(boots.as_ref().map_or(0.0, item_move_speed)))
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "the trade worker stopped".to_owned())?
}
