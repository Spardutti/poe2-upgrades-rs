use crate::build::decode_export_code;
use crate::pob::{BuildStats, PobError, PobWorker};
use eframe::egui;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

#[derive(Debug)]
enum View {
    Empty,
    Waiting(Receiver<Result<BuildStats, PobError>>),
    Stats(BuildStats),
    Failed(String),
}

/// A box for the PoB code, a Calculate button, and the numbers PoB returns.
#[derive(Debug)]
pub(super) struct UpgradeApp {
    code: String,
    worker: PobWorker,
    view: View,
}

impl UpgradeApp {
    pub(super) fn new(worker: PobWorker) -> Self {
        Self {
            code: String::new(),
            worker,
            view: View::Empty,
        }
    }

    fn submit(&mut self) {
        self.view = match decode_export_code(&self.code) {
            Ok(xml) => View::Waiting(self.worker.calc(xml)),
            Err(error) => View::Failed(error.to_string()),
        };
    }

    fn poll(&mut self) {
        let View::Waiting(answer) = &self.view else {
            return;
        };
        self.view = match answer.try_recv() {
            Ok(Ok(stats)) => View::Stats(stats),
            Ok(Err(error)) => View::Failed(error.to_string()),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => View::Failed(PobError::WorkerGone.to_string()),
        };
    }

    fn show_view(&self, ui: &mut egui::Ui) {
        match &self.view {
            View::Empty => {}
            View::Waiting(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("PoB is working… the first build takes a few seconds.");
                });
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
            View::Stats(stats) => show_stats(ui, stats),
            View::Failed(message) => {
                ui.colored_label(egui::Color32::LIGHT_RED, message);
            }
        }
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
            let idle = !matches!(self.view, View::Waiting(_));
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
