use crate::trade_form::TradeForm;
use crate::trade_report::{board_for, report_of, score_mode};
use poe2_upgrades::build::BuildXml;
use poe2_upgrades::pob::{BuildStats, PobWorker, SlotItem};
use poe2_upgrades::trade::{
    Progress, Rates, ScoreJob, ScoreMode, SearchOutcome, SearchReply, TradeReport, score_listings,
};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

/// What scoring the found listings needs besides the listings themselves.
#[derive(Debug)]
pub(crate) struct Scoring<'a> {
    pub current: &'a BuildXml,
    pub form: &'a TradeForm,
    pub target: &'a SlotItem,
    pub your_speed: Option<f64>,
    pub your_charm_slots: Option<u32>,
    pub rates: Option<&'a Rates>,
    pub spirit_gap: f64,
    pub worn: Option<BuildStats>,
}

/// Scores each found listing in your build, then builds the board and the report.
pub(crate) fn scored_reply(
    app: &AppHandle,
    scoring: Scoring<'_>,
    mut found: SearchOutcome,
    on_progress: &Channel<Progress>,
) -> SearchReply {
    let job = ScoreJob {
        current: scoring.current,
        slot: &scoring.form.slot,
        listings: std::mem::take(&mut found.listings),
        your_speed: scoring.your_speed,
        your_charm_slots: scoring.your_charm_slots,
        mode: score_mode(scoring.target),
        worn: scoring.worn,
    };
    let mode = job.mode;
    let scores = score_listings(&app.state::<PobWorker>(), job, |progress| {
        let _ = on_progress.send(progress);
    });
    let board = board_for(mode, scores, (scoring.rates, scoring.form.currency));
    let unique = (mode == ScoreMode::UniqueCopies).then(|| scoring.target.name.clone());
    let report = TradeReport {
        empty_slot: scoring.form.ignore_equipped,
        spirit_gap: Some(scoring.spirit_gap).filter(|gap| *gap > 0.0),
        ..report_of(found, board, unique)
    };
    SearchReply::Done(Box::new(report))
}
