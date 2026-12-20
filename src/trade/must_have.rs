use super::StatIndex;
use super::mod_weights::slot_item_text;
use super::stat_index::{ModKind, template};
use crate::build::parse_item_text;
use crate::pob::{PobError, PobWorker, SlotItem};

/// The explicit mods PoB says can roll on the target's base, as trade site templates, A to Z.
pub fn must_have_choices(
    worker: &PobWorker,
    target: &SlotItem,
    stats: &StatIndex,
) -> Result<Vec<String>, PobError> {
    let item = parse_item_text(&slot_item_text(target)).map_err(|_| PobError::UnreadableItem)?;
    let lines = worker
        .slot_mods(item)
        .recv()
        .unwrap_or(Err(PobError::WorkerGone))?;
    Ok(choices(&lines, stats))
}

fn choices(lines: &[String], stats: &StatIndex) -> Vec<String> {
    let mut templates: Vec<String> = lines
        .iter()
        .map(|line| template(line))
        .filter(|shape| stats.find(ModKind::Explicit, shape).is_some())
        .collect();
    templates.sort();
    templates.dedup();
    templates
}

#[cfg(test)]
#[path = "must_have_tests.rs"]
mod tests;
