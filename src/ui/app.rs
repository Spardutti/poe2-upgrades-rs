use super::trial_view::show_trial;
use crate::build::{decode_export_code, parse_item_text};
use crate::pob::{BuildStats, ItemTrial, PobError, PobWorker};
use eframe::egui;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

#[derive(Debug)]
enum View {
    Empty,
    Waiting(Receiver<Result<BuildStats, PobError>>),
    WaitingTrial(Receiver<Result<ItemTrial, PobError>>),
    Stats(BuildStats),
    Trial(ItemTrial),
    Failed(String),
}

/// Boxes for the PoB code and an item, a Calculate button, and the numbers PoB returns.
#[derive(Debug)]
pub(super) struct UpgradeApp {
    code: String,
    item: String,
    worker: PobWorker,
    view: View,
}

impl UpgradeApp {
    pub(super) fn new(worker: PobWorker) -> Self {
        Self {
            code: String::new(),
            item: String::new(),
            worker,
            view: View::Empty,
        }
    }

    fn submit(&mut self) {
        let xml = match decode_export_code(&self.code) {
            Ok(xml) => xml,
            Err(error) => return self.view = View::Failed(error.to_string()),
        };
        self.view = match parse_item_text(&self.item) {
            Ok(item) => View::WaitingTrial(self.worker.try_item(xml, item)),
            Err(_) => View::Waiting(self.worker.calc(xml)),
        };
    }

    fn poll(&mut self) {
        let next = match &self.view {
            View::Waiting(answer) => received(answer, View::Stats),
            View::WaitingTrial(answer) => received(answer, View::Trial),
            _ => None,
        };
        if let Some(view) = next {
            self.view = view;
        }
    }

    fn show_view(&self, ui: &mut egui::Ui) {
        match &self.view {
            View::Empty => {}
            View::Waiting(_) | View::WaitingTrial(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("PoB is working… the first build takes a few seconds.");
                });
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
            View::Stats(stats) => show_stats(ui, stats),
            View::Trial(trial) => show_trial(ui, trial),
            View::Failed(message) => {
                ui.colored_label(egui::Color32::LIGHT_RED, message);
            }
        }
    }
}

fn received<T>(answer: &Receiver<Result<T, PobError>>, done: fn(T) -> View) -> Option<View> {
    match answer.try_recv() {
        Ok(Ok(value)) => Some(done(value)),
        Ok(Err(error)) => Some(View::Failed(error.to_string())),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(View::Failed(PobError::WorkerGone.to_string())),
    }
}

fn show_stats(ui: &mut egui::Ui, stats: &BuildStats) {
    let rows = [
        ("Combined DPS", format!("{:.1}", stats.combined_dps)),
        ("Life", format!("{:.0}", stats.life)),
        ("Fire res", format!("{:.0}%", stats.fire_res)),
        ("Cold res", format!("{:.0}%", stats.cold_res)),
        ("Lightning res", format!("{:.0}%", stats.lightning_res)),
        ("Chaos res", format!("{:.0}%", stats.chaos_res)),
    ];
    egui::Grid::new("stats").striped(true).show(ui, |ui| {
        for (label, value) in rows {
            ui.label(label);
            ui.label(value);
            ui.end_row();
        }
    });
}

impl eframe::App for UpgradeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Paste your PoB code");
            ui.add(
                egui::TextEdit::multiline(&mut self.code)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            ui.label("Item to try (Ctrl+C in game), or leave empty");
            ui.add(
                egui::TextEdit::multiline(&mut self.item)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY),
            );
            let idle = !matches!(self.view, View::Waiting(_) | View::WaitingTrial(_));
            if ui
                .add_enabled(idle, egui::Button::new("Calculate"))
                .clicked()
            {
                self.submit();
            }
            ui.separator();
            self.show_view(ui);
        });
    }
}
