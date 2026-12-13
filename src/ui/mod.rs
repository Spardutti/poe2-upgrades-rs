mod app;
mod trial_view;

use crate::pob::{PobPaths, PobWorker};
use app::UpgradeApp;

pub fn run(paths: PobPaths) -> anyhow::Result<()> {
    let worker = PobWorker::spawn(paths);
    eframe::run_native(
        "PoE2 Upgrades",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(UpgradeApp::new(worker)))),
    )
    .map_err(|error| anyhow::anyhow!("could not open the window: {error}"))
}
