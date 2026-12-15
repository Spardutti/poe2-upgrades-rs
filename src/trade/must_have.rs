use super::mod_weights::slot_item_text;
use super::stat_index::{ModKind, template};
use super::{Listing, StatIndex};
use crate::build::parse_item_text;
use crate::pob::{BuildStats, PobError, PobWorker, SlotItem};
use crate::upgrade::HideReason;

pub fn spirit_gap(target: &BuildStats, yours: &BuildStats) -> f64 {
    let reserved = target.spirit - target.spirit_unreserved;
    (reserved - yours.spirit).max(0.0)
}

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

/// A bad trade still shows when the listing carries a must-have mod; spirit-short always hides.
pub(crate) fn stays_hidden(reason: HideReason, listing: &Listing, must_have: &[String]) -> bool {
    if reason == HideReason::SpiritShort {
        return true;
    }
    !listing
        .enchants
        .iter()
        .chain(&listing.runes)
        .chain(&listing.implicits)
        .chain(&listing.explicits)
        .any(|line| must_have.contains(&template(line)))
}

#[cfg(test)]
#[path = "must_have_tests.rs"]
mod tests;
