use crate::pob::{ItemTrial, SlotTrial};
use crate::upgrade::{Stat, StatChange, stat_changes};
use eframe::egui;

/// One before / after / change table per slot the item fits, headed by the item it replaces.
pub(super) fn show_trial(ui: &mut egui::Ui, trial: &ItemTrial) {
    if trial.slots.is_empty() {
        ui.label("This item fits no slot in your build.");
        return;
    }
    for slot in &trial.slots {
        show_slot(ui, trial, slot);
        ui.add_space(12.0);
    }
}

fn show_slot(ui: &mut egui::Ui, trial: &ItemTrial, slot: &SlotTrial) {
    let replacing = slot.replacing.as_deref().unwrap_or("nothing");
    ui.strong(format!("{} (replacing {replacing})", slot.slot));
    egui::Grid::new(&slot.slot).striped(true).show(ui, |ui| {
        for header in ["", "Before", "After", "Change"] {
            ui.label(header);
        }
        ui.end_row();
        for row in stat_changes(&trial.before, &slot.stats) {
            show_row(ui, &row);
        }
    });
}

fn show_row(ui: &mut egui::Ui, row: &StatChange) {
    let (label, decimals, unit) = describe(row.stat);
    ui.label(label);
    ui.label(format!("{:.*}{unit}", decimals, row.before));
    ui.label(format!("{:.*}{unit}", decimals, row.after));
    ui.colored_label(
        change_color(row.change),
        format!("{:+.*}{unit}", decimals, row.change),
    );
    ui.end_row();
}

fn describe(stat: Stat) -> (&'static str, usize, &'static str) {
    match stat {
        Stat::CombinedDps => ("Combined DPS", 1, ""),
        Stat::Life => ("Life", 0, ""),
        Stat::FireRes => ("Fire res", 0, "%"),
        Stat::ColdRes => ("Cold res", 0, "%"),
        Stat::LightningRes => ("Lightning res", 0, "%"),
        Stat::ChaosRes => ("Chaos res", 0, "%"),
    }
}

fn change_color(change: f64) -> egui::Color32 {
    if change > 0.0 {
        egui::Color32::LIGHT_GREEN
    } else if change < 0.0 {
        egui::Color32::LIGHT_RED
    } else {
        egui::Color32::GRAY
    }
}
