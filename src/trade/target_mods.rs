use super::StatIndex;
use super::stat_index::ModKind;
use crate::pob::SlotItem;
use std::borrow::Cow;

/// One target line the trade site knows: its ids, its rolled value, and whether a listing must have it.
#[derive(Debug, PartialEq)]
pub(crate) struct TargetMod {
    pub line: String,
    pub ids: Vec<String>,
    pub value: Option<f64>,
    pub required: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) struct TargetMods {
    pub mods: Vec<TargetMod>,
    pub skipped: Vec<String>,
}

/// The target's lines in item order; a line whose ids an earlier line already took is dropped.
pub(crate) fn read_target_mods(target: &SlotItem, stats: &StatIndex) -> TargetMods {
    let lines = target
        .implicits
        .iter()
        .map(|line| (implicit_kind(target, line), line))
        .chain(
            target
                .explicits
                .iter()
                .map(|line| (ModKind::Explicit, line)),
        );
    let mut read = TargetMods {
        mods: Vec::new(),
        skipped: Vec::new(),
    };
    for (kind, line) in lines {
        let line_on_site = trade_line(&target.item_type, line);
        let Some(ids) = stats.find(kind, &line_on_site) else {
            read.skipped.push(line.clone());
            continue;
        };
        if read.mods.iter().any(|known| known.ids == ids) {
            continue;
        }
        read.mods.push(TargetMod {
            line: line.clone(),
            ids: ids.to_vec(),
            value: line_value(line),
            required: is_skill_levels(line) || line.starts_with("Grants Skill: "),
        });
    }
    read
}

/// The site lists an amulet's granted skill apart from its implicits; on a weapon it only repeats the base.
fn implicit_kind(target: &SlotItem, line: &str) -> ModKind {
    if target.item_type == "Amulet" && line.starts_with("Grants Skill: ") {
        ModKind::Skill
    } else {
        ModKind::Implicit
    }
}

/// Staves now roll "more Spell Damage"; PoB builds made before that still say "increased".
pub(super) fn trade_line<'a>(item_type: &str, line: &'a str) -> Cow<'a, str> {
    match line.strip_suffix("% increased Spell Damage") {
        Some(amount) if item_type == "Staff" && amount.parse::<f64>().is_ok() => {
            Cow::Owned(format!("{amount}% more Spell Damage"))
        }
        _ => Cow::Borrowed(line),
    }
}

/// The stat's value as the trade site scores it: the first number, or the mean of "Adds 5 to 10".
pub(super) fn line_value(line: &str) -> Option<f64> {
    let numbers: Vec<f64> = line
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|part| part.parse().ok())
        .filter(|n: &f64| *n > 0.0)
        .collect();
    match numbers.as_slice() {
        [low, high, ..] if line.starts_with("Adds ") => Some((low + high) / 2.0),
        [first, ..] => Some(*first),
        [] => None,
    }
}

/// "+3 to Level of all Spell Skills", "+2 to Level of all Fire Spell Skills".
pub(super) fn is_skill_levels(line: &str) -> bool {
    line.contains(" to Level of all ") && line.ends_with(" Skills")
}

#[cfg(test)]
#[path = "target_mods_tests.rs"]
mod tests;
