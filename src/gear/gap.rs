use super::{Placement, SlotPair};
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{ItemTrial, PobError, PobWorker};
use crate::trade::slot_item_text;
use crate::upgrade::Gain;
use serde::Serialize;

/// How far your item is from the target's in one slot.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Gap {
    /// Your build with the target's item in this slot.
    Gain {
        gain: Gain,
    },
    NothingThere,
    Unplaced {
        placement: Placement,
    },
    CantScore {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SlotGap {
    pub pair: SlotPair,
    pub gap: Gap,
}

/// Your build and the pairs to compare in it.
#[derive(Debug)]
pub struct GapJob<'a> {
    pub current: &'a BuildXml,
    pub pairs: Vec<SlotPair>,
}

/// One PoB trial per scored pair: the target's item in your slot; on_gap hears each pair's index and gap.
pub fn slot_gaps(
    worker: &PobWorker,
    job: GapJob<'_>,
    mut on_gap: impl FnMut(usize, &Gap),
) -> Vec<SlotGap> {
    let GapJob { current, pairs } = job;
    let mut gaps: Vec<SlotGap> = Vec::with_capacity(pairs.len());
    let quick: Vec<Option<Gap>> = pairs.iter().map(gap_without_pob).collect();
    for (index, gap) in quick.iter().enumerate() {
        if let Some(gap) = gap {
            on_gap(index, gap);
        }
    }
    for (index, (pair, quick)) in pairs.into_iter().zip(quick).enumerate() {
        let gap = quick.unwrap_or_else(|| {
            let gap = trial_gap(worker, current, &pair);
            on_gap(index, &gap);
            gap
        });
        gaps.push(SlotGap { pair, gap });
    }
    gaps
}

fn gap_without_pob(pair: &SlotPair) -> Option<Gap> {
    if pair.placement != Placement::Scored {
        return Some(Gap::Unplaced {
            placement: pair.placement,
        });
    }
    pair.target.is_none().then_some(Gap::NothingThere)
}

fn trial_gap(worker: &PobWorker, current: &BuildXml, pair: &SlotPair) -> Gap {
    let Some(target) = &pair.target else {
        return Gap::NothingThere;
    };
    let item = match parse_item_text(&slot_item_text(target)) {
        Ok(item) => item,
        Err(error) => return cant_score(error),
    };
    let trial = worker.try_item(current.clone(), item).recv();
    gap_from_trial(trial.unwrap_or(Err(PobError::WorkerGone)), &pair.slot)
}

fn gap_from_trial(trial: Result<ItemTrial, PobError>, slot: &str) -> Gap {
    let trial = match trial {
        Ok(trial) => trial,
        Err(error) => return cant_score(error),
    };
    match trial.slots.iter().find(|fit| fit.slot == slot) {
        Some(fit) => Gap::Gain {
            gain: Gain::between(&trial.before, &fit.stats),
        },
        None => Gap::CantScore {
            message: format!("the target's item does not fit your {slot}"),
        },
    }
}

fn cant_score(error: impl std::fmt::Display) -> Gap {
    Gap::CantScore {
        message: error.to_string(),
    }
}

#[cfg(test)]
#[path = "gap_tests.rs"]
mod tests;
