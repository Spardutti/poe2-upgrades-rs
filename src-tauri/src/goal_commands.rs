use poe2_upgrades::build::ResistPenalty;
use poe2_upgrades::goal::GoalReply;
use poe2_upgrades::trade::{Budget, Currency, Progress, Sellers};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::ipc::Channel;

#[derive(Debug, Deserialize)]
pub struct GoalForm {
    pub current_code: String,
    pub resist_penalty: Option<ResistPenalty>,
    /// The mod's trade site template.
    pub template: String,
    pub total: f64,
    pub slots: Vec<String>,
    pub league: String,
    /// For the whole set.
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum GoalProgress {
    Slot { slot: String, progress: Progress },
    Sets { progress: Progress },
}

/// Every one-number mod that can roll on at least one of slots, A to Z.
#[tauri::command]
pub async fn goal_mods(
    _code: String,
    _slots: Vec<String>,
    _app: AppHandle,
) -> Result<Vec<String>, String> {
    unimplemented!("stub: must_have_choices for each slot's start item, joined")
}

#[tauri::command]
pub async fn goal_search(
    _form: GoalForm,
    _on_progress: Channel<GoalProgress>,
    _app: AppHandle,
) -> Result<GoalReply, String> {
    unimplemented!("stub: empty the slots, one run_search per slot, fill_pool, combine, best_sets")
}
