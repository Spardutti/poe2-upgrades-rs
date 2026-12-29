use super::avoid::without_avoided;
use super::stat_index::{ModKind, template};
use super::target_mods::{TargetMod, TargetMods, is_skill_levels, line_value, read_target_mods};
use super::{ModWeights, SearchRequest, StatIndex};
use crate::pob::SlotItem;

pub(crate) const MAX_SEARCH_MODS: usize = 10;

/// The search mods without the avoided ones, useless skill levels and capped resists; those resists stay when nothing else is left.
pub(super) fn weighed_mods(
    request: &SearchRequest,
    stats: &StatIndex,
    weights: &ModWeights,
) -> TargetMods {
    let without = |lines: &[String]| {
        let target = without_avoided(&request.target, lines);
        search_mods(&target, stats, &weights.without(lines))
    };
    let unwanted = [request.avoid.clone(), useless_levels(&request.weights)].concat();
    let mods = without(&[unwanted.clone(), request.resist_needs.settled()].concat());
    if mods.mods.is_empty() {
        without(&unwanted)
    } else {
        mods
    }
}

fn useless_levels(weights: &ModWeights) -> Vec<String> {
    weights
        .lines()
        .filter(|(line, worth)| **worth == 0.0 && is_skill_levels(line))
        .map(|(line, _)| template(line))
        .collect()
}

/// The required and unweighed mods, then the item's own and the rollable lines by worth of one roll, 10 in all; no weights keep every own mod.
pub(crate) fn search_mods(
    target: &SlotItem,
    stats: &StatIndex,
    weights: &ModWeights,
) -> TargetMods {
    let read = read_target_mods(target, stats);
    if weights.is_empty() {
        return read;
    }
    let (mut mods, own): (Vec<_>, Vec<_>) = read
        .mods
        .into_iter()
        .map(|m| levels_optional_when_weighed(m, weights))
        .partition(|m| m.required || weights.per_point(&m.line).is_none());
    let rollable = weights
        .lines()
        .filter(|(line, _)| !is_own_line(target, line))
        .filter_map(|(line, _)| rollable_mod(line, stats));
    let best = best_mods(&mods, weights, own.into_iter().chain(rollable));
    let room = MAX_SEARCH_MODS.saturating_sub(mods.len());
    mods.extend(best.into_iter().take(room));
    TargetMods {
        mods,
        skipped: read.skipped,
    }
}

/// +4 to all spells can beat +5 to cold spells, so levels with a known worth compete by score.
fn levels_optional_when_weighed(found: TargetMod, weights: &ModWeights) -> TargetMod {
    let weighed = is_skill_levels(&found.line) && weights.per_point(&found.line).is_some();
    TargetMod {
        required: found.required && !weighed,
        ..found
    }
}

/// Ties go by line so the search is the same every time.
fn best_mods(
    taken: &[TargetMod],
    weights: &ModWeights,
    candidates: impl Iterator<Item = TargetMod>,
) -> Vec<TargetMod> {
    let mut ranked: Vec<(f64, TargetMod)> = Vec::new();
    for candidate in candidates {
        let Some(per_point) = weights.per_point(&candidate.line) else {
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
pub(super) fn is_own_line(target: &SlotItem, line: &str) -> bool {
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
