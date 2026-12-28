use super::Listing;
use super::charm_slots::{CharmSlotChange, charm_slot_change};
use super::item_text::listing_item_text;
use super::move_speed::{SpeedDrop, speed_drop};
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{BuildStats, ItemTrial, PobError, PobWorker};
use crate::upgrade::{
    AttributeFlag, Gain, HideReason, ResistFlag, StatChange, Verdict, attribute_flags, judge,
    losses, resist_flags, stat_changes,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Score {
    Upgrade {
        gain: Gain,
        flags: Vec<ResistFlag>,
        attribute_flags: Vec<AttributeFlag>,
        slower: Option<SpeedDrop>,
        charm_slots: Option<CharmSlotChange>,
        /// Filled only for a copy of the target's unique.
        losses: Vec<StatChange>,
        /// Every stat before and after, for the totals the listing shows.
        totals: Vec<StatChange>,
    },
    NotUpgrade {
        reason: HideReason,
    },
    CantScore {
        message: String,
    },
}

/// Upgrades hides bad trades; UniqueCopies shows every copy of the target's unique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreMode {
    Upgrades,
    UniqueCopies,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub scored: usize,
    pub total: usize,
}

#[derive(Debug)]
pub struct ScoreJob<'a> {
    pub current: &'a BuildXml,
    pub slot: &'a str,
    pub listings: Vec<Listing>,
    /// Your boots' speed when the slot is Boots; None skips the speed check.
    pub your_speed: Option<f64>,
    /// Your belt's charm slots when the slot is Belt; None skips the check.
    pub your_charm_slots: Option<u32>,
    pub mode: ScoreMode,
    /// Your real build's stats when current has the slot emptied; None when current is your real build.
    pub worn: Option<BuildStats>,
}

/// One PoB trial per listing, in order; progress hears after each one.
pub fn score_listings(
    worker: &PobWorker,
    job: ScoreJob<'_>,
    mut progress: impl FnMut(Progress),
) -> Vec<(Listing, Score)> {
    let total = job.listings.len();
    let try_listing = |listing: &Listing| {
        let item = match parse_item_text(&listing_item_text(listing)) {
            Ok(item) => item,
            Err(error) => {
                return Score::CantScore {
                    message: error.to_string(),
                };
            }
        };
        let trial = worker.try_item(job.current.clone(), item).recv();
        let trial = trial.unwrap_or(Err(PobError::WorkerGone));
        match job.mode {
            ScoreMode::Upgrades => score_of(trial, job.slot, job.worn.as_ref()),
            ScoreMode::UniqueCopies => copy_score_of(trial, job.slot, job.worn.as_ref()),
        }
    };
    let mut scored = Vec::with_capacity(total);
    for listing in job.listings {
        let mut score = try_listing(&listing);
        mark_slower(&mut score, &listing, job.your_speed);
        mark_charm_slots(&mut score, &listing, job.your_charm_slots);
        scored.push((listing, score));
        progress(Progress {
            scored: scored.len(),
            total,
        });
    }
    scored
}

fn mark_slower(score: &mut Score, listing: &Listing, your_speed: Option<f64>) {
    if let Score::Upgrade { slower, .. } = score {
        *slower = your_speed.and_then(|yours| speed_drop(listing, yours));
    }
}

fn mark_charm_slots(score: &mut Score, listing: &Listing, your_charm_slots: Option<u32>) {
    if let Score::Upgrade { charm_slots, .. } = score {
        *charm_slots = your_charm_slots.and_then(|yours| charm_slot_change(listing, yours));
    }
}

/// judge() on the trial's entry for slot, spirit against worn when given; a PoB error or a misfit is CantScore.
fn score_of(trial: Result<ItemTrial, PobError>, slot: &str, worn: Option<&BuildStats>) -> Score {
    let (mut before, after) = match fitting(trial, slot) {
        Ok(pair) => pair,
        Err(message) => return Score::CantScore { message },
    };
    let totals = stat_changes(worn.unwrap_or(&before), &after);
    if let Some(worn) = worn {
        before.spirit_unreserved = worn.spirit_unreserved;
    }
    if let Verdict::Hidden { reason } = judge(&before, &after) {
        return Score::NotUpgrade { reason };
    }
    Score::Upgrade {
        gain: Gain::between(&before, &after),
        flags: resist_flags(&before, &after),
        attribute_flags: attribute_flags(&before, &after),
        slower: None,
        charm_slots: None,
        losses: Vec::new(),
        totals,
    }
}

/// Like score_of, but never hides the copy for a bad trade.
fn copy_score_of(
    trial: Result<ItemTrial, PobError>,
    slot: &str,
    worn: Option<&BuildStats>,
) -> Score {
    let (before, after) = match fitting(trial, slot) {
        Ok(pair) => pair,
        Err(message) => return Score::CantScore { message },
    };
    let yours = worn.unwrap_or(&before);
    Score::Upgrade {
        gain: Gain::between(&before, &after),
        flags: resist_flags(&before, &after),
        attribute_flags: attribute_flags(&before, &after),
        slower: None,
        charm_slots: None,
        losses: losses(yours, &after),
        totals: stat_changes(yours, &after),
    }
}

/// The build before, then with the listing in slot; the message on a PoB error or a listing that does not fit.
fn fitting(
    trial: Result<ItemTrial, PobError>,
    slot: &str,
) -> Result<(BuildStats, BuildStats), String> {
    let trial = trial.map_err(|error| error.to_string())?;
    let fit = trial.slots.into_iter().find(|fit| fit.slot == slot);
    let fit = fit.ok_or_else(|| format!("does not fit {slot}"))?;
    Ok((trial.before, fit.stats))
}

#[cfg(test)]
#[path = "score_tests.rs"]
mod tests;
