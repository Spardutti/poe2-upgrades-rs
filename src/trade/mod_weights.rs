use super::StatIndex;
use super::rollable_weights::weigh_rollable;
use super::stat_index::template;
use super::target_mods::read_target_mods;
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{BuildStats, ItemTrial, PobError, PobWorker, Rarity, SlotItem};
use crate::upgrade::Gain;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub(super) const SEPARATOR: &str = "--------";

/// What one point of each target mod line is worth to the build; empty keeps the 1/value weights.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModWeights(HashMap<String, f64>);

impl ModWeights {
    pub(crate) fn per_point(&self, line: &str) -> Option<f64> {
        self.0.get(line).copied()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn without(&self, avoid: &[String]) -> Self {
        let kept = self
            .0
            .iter()
            .filter(|(line, _)| !avoid.contains(&template(line)));
        Self(kept.map(|(line, weight)| (line.clone(), *weight)).collect())
    }

    /// Target and rollable lines alike, in no set order.
    pub(crate) fn lines(&self) -> std::collections::hash_map::Iter<'_, String, f64> {
        self.0.iter()
    }
}

/// Complete weights may be saved; partial ones came from a failed PoB call and are used once.
#[derive(Debug, Clone, PartialEq)]
pub enum Weighed {
    Complete(ModWeights),
    Partial(ModWeights),
}

#[derive(Debug)]
pub struct WeighJob<'a> {
    pub current: &'a BuildXml,
    pub slot: &'a str,
    pub target: &'a SlotItem,
}

/// One PoB trial with the whole target, one per mod line without it, one per rollable line added; a failed target trial gives empty weights.
pub fn weigh_mods(worker: &PobWorker, stats: &StatIndex, job: &WeighJob<'_>) -> Weighed {
    if job.target.rarity == Rarity::Unique {
        return Weighed::Complete(ModWeights::default());
    }
    let full = slot_item_text(job.target);
    let Ok(Some(with)) = trial(worker, job, &full) else {
        return Weighed::Complete(ModWeights::default());
    };
    let mut target = HashMap::new();
    for target_mod in read_target_mods(job.target, stats).mods {
        let Ok(Some(without)) = trial(worker, job, &without_line(&full, &target_mod.line)) else {
            return Weighed::Complete(ModWeights::default());
        };
        let worth = worth_per_point(&with, &without, target_mod.value);
        target.insert(target_mod.line, worth);
    }
    with_rollable(target, weigh_rollable(worker, job, &with))
}

/// Rollable lines never replace a target line; no rollable set means PoB failed, so the result is Partial.
fn with_rollable(target: HashMap<String, f64>, rollable: Option<HashMap<String, f64>>) -> Weighed {
    let complete = rollable.is_some();
    let mut weights = target;
    for (line, worth) in rollable.into_iter().flatten() {
        weights.entry(line).or_insert(worth);
    }
    let weights = if weights.values().all(|worth| *worth == 0.0) {
        ModWeights::default()
    } else {
        ModWeights(weights)
    };
    if complete {
        Weighed::Complete(weights)
    } else {
        Weighed::Partial(weights)
    }
}

/// PoB crashed, timed out or is gone, so a later run may answer.
#[derive(Debug, PartialEq)]
pub(super) struct PobFailed;

/// None when the item or slot can never be weighed; an error when PoB itself failed.
pub(super) fn trial(
    worker: &PobWorker,
    job: &WeighJob<'_>,
    text: &str,
) -> Result<Option<BuildStats>, PobFailed> {
    let Ok(item) = parse_item_text(text) else {
        return Ok(None);
    };
    let answer = worker.try_item(job.current.clone(), item).recv();
    slot_fit(answer.unwrap_or(Err(PobError::WorkerGone)), job.slot)
}

fn slot_fit(
    answer: Result<ItemTrial, PobError>,
    slot: &str,
) -> Result<Option<BuildStats>, PobFailed> {
    match answer {
        Ok(trial) => Ok(trial
            .slots
            .into_iter()
            .find(|fit| fit.slot == slot)
            .map(|fit| fit.stats)),
        Err(PobError::UnreadableItem) => Ok(None),
        Err(_) => Err(PobFailed),
    }
}

pub(super) fn worth_per_point(with: &BuildStats, without: &BuildStats, value: Option<f64>) -> f64 {
    let gain = Gain::between(without, with);
    let worth = gain.dps_pct + gain.ehp_score();
    (worth / value.unwrap_or(1.0)).max(0.0)
}

pub(crate) fn slot_item_text(target: &SlotItem) -> String {
    let rarity = match target.rarity {
        Rarity::Normal => "Normal",
        Rarity::Magic => "Magic",
        Rarity::Rare => "Rare",
        Rarity::Unique => "Unique",
        Rarity::Relic => "Relic",
    };
    let named = matches!(target.rarity, Rarity::Rare | Rarity::Unique);
    let name_holds_base = target.name.contains(&target.base);
    let mut lines = vec![format!("Rarity: {rarity}")];
    if named || name_holds_base {
        lines.push(target.name.clone());
    }
    if target.name != target.base && (named || !name_holds_base) {
        lines.push(target.base.clone());
    }
    let sections = [
        (&target.enchants, " (enchant)"),
        (&target.runes, " (rune)"),
        (&target.implicits, " (implicit)"),
        (&target.explicits, ""),
    ];
    for (mods, mark) in sections {
        if mods.is_empty() {
            continue;
        }
        lines.push(SEPARATOR.to_owned());
        lines.extend(mods.iter().map(|line| format!("{line}{mark}")));
    }
    lines.join("\n")
}

/// Drops only the first copy, implicit or not, and a separator left with nothing after it.
fn without_line(text: &str, line: &str) -> String {
    let implicit = format!("{line} (implicit)");
    let mut dropped = false;
    let mut kept: Vec<&str> = Vec::new();
    for next in text.lines() {
        if !dropped && (next == line || next == implicit) {
            dropped = true;
            continue;
        }
        if next == SEPARATOR && kept.last() == Some(&SEPARATOR) {
            continue;
        }
        kept.push(next);
    }
    if kept.last() == Some(&SEPARATOR) {
        kept.pop();
    }
    kept.join("\n")
}

#[cfg(test)]
#[path = "mod_weights_tests.rs"]
mod tests;
