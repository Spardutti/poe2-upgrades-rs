use super::stat_index::ModKind;
use super::target_mods::{TargetMod, TargetMods, line_value, read_target_mods};
use super::{ModWeights, StatIndex};
use crate::pob::SlotItem;

pub(crate) const MAX_SEARCH_MODS: usize = 10;

/// The target's mods the build values, then the best rollable lines by worth of one roll, 10 in all.
pub(crate) fn search_mods(
    target: &SlotItem,
    stats: &StatIndex,
    weights: &ModWeights,
) -> TargetMods {
    let mut read = read_target_mods(target, stats);
    if !weights.is_empty() {
        read.mods
            .retain(|m| m.required || weights.per_point(&m.line) != Some(0.0));
        let room = MAX_SEARCH_MODS.saturating_sub(read.mods.len());
        let rollable = weights
            .lines()
            .filter(|(line, _)| !is_own_line(target, line));
        let best = best_rollable(&read.mods, stats, rollable);
        read.mods.extend(best.into_iter().take(room));
    }
    read
}

/// Ties go by line so the search is the same every time.
fn best_rollable<'a>(
    taken: &[TargetMod],
    stats: &StatIndex,
    lines: impl Iterator<Item = (&'a String, &'a f64)>,
) -> Vec<TargetMod> {
    let mut ranked: Vec<(f64, TargetMod)> = Vec::new();
    for (line, per_point) in lines {
        let Some(candidate) = rollable_mod(line, stats) else {
            continue;
        };
        let worth = per_point * candidate.value.unwrap_or(1.0);
        if worth <= 0.0 || taken.iter().any(|m| m.ids == candidate.ids) {
            continue;
        }
        match ranked
            .iter_mut()
            .find(|(_, held)| held.ids == candidate.ids)
        {
            Some(held) if worth > held.0 => *held = (worth, candidate),
            Some(_) => {}
            None => ranked.push((worth, candidate)),
        }
    }
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.line.cmp(&b.1.line)));
    ranked.into_iter().map(|(_, m)| m).collect()
}

/// The target's implicits are weighed too; looked up as explicits they would search twice.
fn is_own_line(target: &SlotItem, line: &str) -> bool {
    target
        .implicits
        .iter()
        .chain(&target.explicits)
        .any(|own| own == line)
}

fn rollable_mod(line: &str, stats: &StatIndex) -> Option<TargetMod> {
    Some(TargetMod {
        line: line.to_owned(),
        ids: stats.find(ModKind::Explicit, line)?.to_vec(),
        value: line_value(line),
        required: false,
    })
}

#[cfg(test)]
#[path = "search_mods_tests.rs"]
mod tests;
