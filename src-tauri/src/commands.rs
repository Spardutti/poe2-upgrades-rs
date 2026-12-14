use poe2_upgrades::build::{BuildSummary, build_summary, decode_export_code};
use poe2_upgrades::pob::PobError;
use std::sync::mpsc::Receiver;

#[tauri::command]
pub fn summarize_build(code: String) -> Option<BuildSummary> {
    build_summary(&decode_export_code(&code).ok()?)
}

pub(crate) async fn wait<T: Send + 'static>(
    answer: Receiver<Result<T, PobError>>,
) -> Result<T, PobError> {
    tauri::async_runtime::spawn_blocking(move || answer.recv())
        .await
        .map_err(|_| PobError::WorkerGone)?
        .map_err(|_| PobError::WorkerGone)?
}
