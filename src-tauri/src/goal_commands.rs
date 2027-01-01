use crate::login_commands::session_of;
use crate::trade_commands::{TradeState, blocking, ninja_rates};
use poe2_upgrades::goal::{
    GoalForm, GoalProgress, GoalReply, GoalRun, check_goal, one_number_mods,
};
use poe2_upgrades::pob::PobWorker;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

/// Every one-number mod that can roll on at least one of slots, A to Z.
#[tauri::command]
pub async fn goal_mods(
    code: String,
    slots: Vec<String>,
    app: AppHandle,
    state: State<'_, TradeState>,
) -> Result<Vec<String>, String> {
    let state = state.inner().clone();
    blocking(move || one_number_mods(&app.state::<PobWorker>(), &code, &slots, &*state.stats()?))
        .await
}

/// Searches each slot on the trade site, mixes the listings into sets, and scores the likeliest ones whole.
#[tauri::command]
pub async fn goal_search(
    form: GoalForm,
    on_progress: Channel<GoalProgress>,
    app: AppHandle,
    state: State<'_, TradeState>,
) -> Result<GoalReply, String> {
    check_goal(&form)?;
    let client = state.client().with_session(session_of(&app));
    let rates = ninja_rates(&client, &form.league).await;
    let state = state.inner().clone();
    blocking(move || {
        let run = GoalRun {
            worker: &app.state::<PobWorker>(),
            api: &client,
            stats: &*state.stats()?,
            weights: state.weight_cache(&app),
            rates: rates.as_ref(),
            form: &form,
        };
        run.reply(&|progress| {
            let _ = on_progress.send(progress);
        })
    })
    .await
}
