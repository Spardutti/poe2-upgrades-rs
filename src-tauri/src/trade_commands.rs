use crate::login_commands::session_of;
use crate::trade_form::{
    TradeForm, check_budget, is_swap, read_form, resist_needs_for, scored_build, spirit_gap_for,
    worn_stats,
};
use crate::trade_report::offer_or_error;
use crate::trade_scoring::{Scoring, scored_reply};
use crate::worn_item::{belt_charm_slots, boots_speed, min_spirit, read_worn};
use poe2_upgrades::pob::PobWorker;
use poe2_upgrades::trade::{
    League, ModWeights, Progress, Rates, SearchReply, StatIndex, TradeClient, WeighJob,
    WeightCache, count_your_runes, listed_report, run_search, speed_beyond_your_runes,
    visit_hideout as travel, weigh_mods, within_cap, worn_with_runes,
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

    pub(crate) fn client(&self) -> TradeClient {
        self.client.clone()
    }

    fn weights_for(&self, app: &AppHandle, stats: &StatIndex, job: &WeighJob<'_>) -> ModWeights {
        let worker = app.state::<PobWorker>();
        self.weight_cache(app)
            .get_or_weigh(job, || weigh_mods(&worker, stats, job))
    }

    /// Loaded on first use; the file sits in the app's data folder.
    pub(crate) fn weight_cache(&self, app: &AppHandle) -> &WeightCache {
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

/// Starts from your item in form.slot, searches the trade site for the mods worth most to your build,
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
    let your_item = read_worn(&form, &current, &worker).await?;
    let your_speed = boots_speed(&form, &your_item);
    let runed = worn_with_runes(your_item.item.as_ref(), &request.target.item_type);
    request.min_move_speed = your_speed
        .map(|speed| runed.map_or(speed, |worn| speed_beyond_your_runes(speed, worn)))
        .filter(|speed| form.keep_move_speed && *speed > 0.0);
    let your_charm_slots = belt_charm_slots(&form, &your_item);
    request.min_spirit = min_spirit(&form, &your_item);
    let needs = resist_needs_for(&form, &current, &worker).await?;
    request.resist_needs = runed.map_or(needs, |worn| needs.beyond_your_runes(worn));
    let spirit_gap = spirit_gap_for(&form, &current, &worker).await?;
    let scored = scored_build(&form, &current)?;
    let worn = worn_stats(&form, &current, &worker).await?;
    let state = state.inner().clone();
    let swap = is_swap(&form);
    blocking(move || {
        let stats = state.stats()?;
        if !swap {
            let job = WeighJob {
                current: &current,
                slot: &form.slot,
                target: &request.target,
            };
            request.weights = state.weights_for(&app, &stats, &job);
        }
        let mut found = match run_search(&client, &stats, &request) {
            Ok(found) => found,
            Err(error) => return offer_or_error(error),
        };
        found
            .listings
            .retain(|listing| within_cap(listing, request.budget, rates.as_ref()));
        if swap {
            let listed = listed_report(found, rates.as_ref(), form.currency);
            return Ok(SearchReply::Listed(Box::new(listed)));
        }
        count_your_runes(
            &mut found.listings,
            your_item.item.as_ref(),
            &request.target.item_type,
        );
        let scoring = Scoring {
            current: &scored,
            form: &form,
            target: &request.target,
            your_speed,
            your_charm_slots,
            rates: rates.as_ref(),
            spirit_gap,
            worn,
        };
        Ok(scored_reply(&app, scoring, found, &on_progress))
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
pub(crate) async fn ninja_rates(client: &TradeClient, league: &str) -> Option<Rates> {
    let (client, league) = (client.clone(), league.to_owned());
    blocking(move || Ok(client.ninja_rates(&league).ok()))
        .await
        .ok()
        .flatten()
}

pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "the trade worker stopped".to_owned())?
}
