use poe2_upgrades::build::{
    BuildSummary, Request, ResistPenalty, build_summary, decode_export_code, read_request,
};
use poe2_upgrades::pob::{PobError, PobWorker};
use poe2_upgrades::upgrade::{Outcome, trial_outcome};
use std::sync::mpsc::Receiver;
use tauri::State;

/// Reads the two pasted boxes, asks PoB, and returns what the screen shows, or the error in plain words.
#[tauri::command]
pub async fn calculate(
    code: String,
    item: String,
    resist_penalty: Option<ResistPenalty>,
    worker: State<'_, PobWorker>,
) -> Result<Outcome, String> {
    let outcome = match read_request(&code, &item).map_err(|error| error.to_string())? {
        Request::Calc(xml) => wait(worker.calc(xml.with_resist_penalty(resist_penalty)))
            .await
            .map(|stats| Outcome::Stats { stats }),
        Request::Trial(xml, item) => {
            let xml = xml.with_resist_penalty(resist_penalty);
            wait(worker.try_item(xml, item)).await.map(trial_outcome)
        }
    };
    outcome.map_err(|error| error.to_string())
}

/// None for a blank or unreadable code, so the label just shows nothing.
#[tauri::command]
pub fn summarize_build(code: String) -> Option<BuildSummary> {
    build_summary(&decode_export_code(&code).ok()?)
}

/// Blocks on PoB's answer off the async threads; a dropped sender is PobError::WorkerGone.
pub(crate) async fn wait<T: Send + 'static>(
    answer: Receiver<Result<T, PobError>>,
) -> Result<T, PobError> {
    tauri::async_runtime::spawn_blocking(move || answer.recv())
        .await
        .map_err(|_| PobError::WorkerGone)?
        .map_err(|_| PobError::WorkerGone)?
}
