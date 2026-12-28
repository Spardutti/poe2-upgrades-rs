use crate::trade_commands::{TradeState, blocking};
use crate::trade_form::{TradeForm, read_form};
use poe2_upgrades::pob::PobWorker;
use poe2_upgrades::trade::must_have_choices;
use tauri::{AppHandle, Manager, State};

/// The mods that can roll on the item the search starts from, for the Must have picker.
#[tauri::command]
pub async fn must_have_options(
    form: TradeForm,
    app: AppHandle,
    worker: State<'_, PobWorker>,
    state: State<'_, TradeState>,
) -> Result<Vec<String>, String> {
    let (_, request) = read_form(&form, &worker, None).await?;
    let state = state.inner().clone();
    blocking(move || {
        let stats = state.stats()?;
        must_have_choices(&app.state::<PobWorker>(), &request.target, &stats)
            .map_err(|e| e.to_string())
    })
    .await
}
