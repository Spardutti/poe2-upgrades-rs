use super::mod_weights::{PobFailed, SEPARATOR, WeighJob, slot_item_text, trial, worth_per_point};
use super::target_mods::line_value;
use crate::build::parse_item_text;
use crate::pob::{BuildStats, PobWorker};
use std::collections::HashMap;

/// Per point, what each line that can roll on the target's base adds on top of the whole target; None when PoB fails.
pub(super) fn weigh_rollable(
    worker: &PobWorker,
    job: &WeighJob<'_>,
    with: &BuildStats,
) -> Option<HashMap<String, f64>> {
    let full = slot_item_text(job.target);
    rollable_lines(worker, &full)?
        .into_iter()
        .filter_map(|line| {
            let plus = trial(worker, job, &with_line(&full, &line)).transpose()?;
            Some(plus.map(|plus| {
                let worth = worth_per_point(&plus, with, line_value(&line));
                (line, worth)
            }))
        })
        .collect::<Result<_, PobFailed>>()
        .ok()
}

fn rollable_lines(worker: &PobWorker, full: &str) -> Option<Vec<String>> {
    let item = parse_item_text(full).ok()?;
    worker.slot_mods(item).recv().ok()?.ok()
}

pub(super) fn with_line(text: &str, line: &str) -> String {
    let marks = [" (enchant)", " (rune)", " (implicit)"];
    let explicits_last = text.contains(SEPARATOR)
        && text
            .lines()
            .last()
            .is_some_and(|last| !marks.iter().any(|mark| last.ends_with(mark)));
    if explicits_last {
        format!("{text}\n{line}")
    } else {
        format!("{text}\n{SEPARATOR}\n{line}")
    }
}

#[cfg(test)]
#[path = "rollable_weights_tests.rs"]
mod tests;
