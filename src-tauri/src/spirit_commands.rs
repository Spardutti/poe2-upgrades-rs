use crate::trade_form::{TradeForm, read_current, spirit_gap_for};
use poe2_upgrades::pob::PobWorker;
use tauri::State;

#[tauri::command]
pub async fn spirit_gap(form: TradeForm, worker: State<'_, PobWorker>) -> Result<f64, String> {
    let current = read_current(&form)?;
    spirit_gap_for(&form, &current, &worker).await
}
