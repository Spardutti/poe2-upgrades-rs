use crate::login_commands::session_of;
use crate::trade_form::{TradeForm, boots_speed, check_budget, read_form};
use poe2_upgrades::pob::{PobWorker, Rarity, SlotItem};
use poe2_upgrades::trade::{
    Board, League, LowerBaseOffer, ModWeights, Progress, Rates, ScoreJob, ScoreMode, SearchOutcome,
    SearchReply, StatIndex, TradeClient, TradeError, TradeReport, WeighJob, WeightCache,
    build_board, build_copies_board, run_search, score_listings, visit_hideout as travel,
    weigh_mods, within_cap,
};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

/// The shared trade client and the mod list, downloaded at start and again on demand if that failed.
#[derive(Debug, Clone)]
pub struct TradeState {
    client: TradeClient,
    stats: Arc<Mutex<Option<Arc<StatIndex>>>>,
    weights: Arc<OnceLock<WeightCache>>,
}

impl TradeState {
    pub fn new() -> Self {
        Self {
            client: TradeClient::anonymous(),
            stats: Arc::new(Mutex::new(None)),
            weights: Arc::default(),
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

    fn weights_for(&self, app: &AppHandle, stats: &StatIndex, job: &WeighJob<'_>) -> ModWeights {
        let worker = app.state::<PobWorker>();
        self.weight_cache(app)
            .get_or_weigh(job, || weigh_mods(&worker, stats, job))
    }

    /// Loaded on first use; the file sits in the app's data folder.
    fn weight_cache(&self, app: &AppHandle) -> &WeightCache {
        self.weights.get_or_init(|| {
            let folder = app.path().app_data_dir().unwrap_or_default();
            WeightCache::load(folder.join("mod_weights.json"))
        })
    }

    fn cached_stats(&self) -> Option<Arc<StatIndex>> {
        self.stats
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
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
/// then scores each listing in the current build; a base above your level asks about a lower one.
#[tauri::command]
pub async fn search_trade(
    form: TradeForm,
    on_progress: Channel<Progress>,
    app: AppHandle,
    worker: State<'_, PobWorker>,
    state: State<'_, TradeState>,
) -> Result<SearchReply, String> {
    check_budget(&form)?;
    let client = state.client.with_session(session_of(&app));
    let rates = ninja_rates(&client, &form.league).await;
    let (current, mut request) = read_form(&form, &worker, rates.as_ref()).await?;
    let your_speed = boots_speed(&form, &current, &worker).await?;
    request.min_move_speed = your_speed.filter(|speed| form.keep_move_speed && *speed > 0.0);
    let state = state.inner().clone();
    blocking(move || {
        let stats = state.stats()?;
        let job = WeighJob {
            current: &current,
            slot: &form.slot,
            target: &request.target,
        };
        request.weights = state.weights_for(&app, &stats, &job);
        let mut found = match run_search(&client, &stats, &request) {
            Ok(found) => found,
            Err(error) => return offer_or_error(error),
        };
        found
            .listings
            .retain(|listing| within_cap(listing, request.budget, rates.as_ref()));
        let job = ScoreJob {
            current: &current,
            slot: &form.slot,
            listings: std::mem::take(&mut found.listings),
            your_speed,
            mode: score_mode(&request.target),
        };
        let mode = job.mode;
        let scores = score_listings(&app.state::<PobWorker>(), job, |progress| {
            let _ = on_progress.send(progress);
        });
        let (board, unique) = match mode {
            ScoreMode::Upgrades => (build_board(scores, rates.as_ref(), form.currency), None),
            ScoreMode::UniqueCopies => (
                build_copies_board(scores, rates.as_ref(), form.currency),
                Some(request.target.name.clone()),
            ),
        };
        Ok(SearchReply::Done(Box::new(report_of(found, board, unique))))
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

/// None when poe.ninja fails; prices then stay unconverted.
async fn ninja_rates(client: &TradeClient, league: &str) -> Option<Rates> {
    let (client, league) = (client.clone(), league.to_owned());
    blocking(move || Ok(client.ninja_rates(&league).ok()))
        .await
        .ok()
        .flatten()
}

fn score_mode(target: &SlotItem) -> ScoreMode {
    match target.rarity {
        Rarity::Unique => ScoreMode::UniqueCopies,
        _ => ScoreMode::Upgrades,
    }
}

fn report_of(found: SearchOutcome, board: Board, unique: Option<String>) -> TradeReport {
    TradeReport {
        query_id: found.query_id,
        total: found.total,
        sort: found.sort,
        skipped_mods: found.skipped_mods,
        wait_secs: found.wait_secs,
        unique,
        board,
    }
}

fn offer_or_error(error: TradeError) -> Result<SearchReply, String> {
    match error {
        TradeError::BaseAboveLevel {
            base,
            needs,
            level,
            lower: Some(lower),
        } => Ok(SearchReply::LowerBase(LowerBaseOffer {
            base,
            needs,
            level,
            lower,
        })),
        other => Err(other.to_string()),
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "the trade worker stopped".to_owned())?
}
