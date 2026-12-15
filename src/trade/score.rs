use super::Listing;
use super::item_text::listing_item_text;
use super::move_speed::{SpeedDrop, speed_drop};
use super::must_have::stays_hidden;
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
    pub mode: ScoreMode,
    /// Must-have templates; a listing carrying one is shown despite a bad trade.
    pub must_have: Vec<String>,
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
            ScoreMode::Upgrades => score_of(trial, job.slot, |reason| {
                stays_hidden(reason, listing, &job.must_have)
            }),
            ScoreMode::UniqueCopies => copy_score_of(trial, job.slot),
        }
    };
    let mut scored = Vec::with_capacity(total);
    for listing in job.listings {
        let mut score = try_listing(&listing);
        mark_slower(&mut score, &listing, job.your_speed);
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

/// judge() on the trial's entry for slot, unless hides says no; a PoB error or a misfit is CantScore.
fn score_of(
    trial: Result<ItemTrial, PobError>,
    slot: &str,
    hides: impl Fn(HideReason) -> bool,
) -> Score {
    let (before, after) = match fitting(trial, slot) {
        Ok(pair) => pair,
        Err(message) => return Score::CantScore { message },
    };
    if let Verdict::Hidden { reason } = judge(&before, &after)
        && hides(reason)
    {
        return Score::NotUpgrade { reason };
    }
    Score::Upgrade {
        gain: Gain::between(&before, &after),
        flags: resist_flags(&before, &after),
        attribute_flags: attribute_flags(&before, &after),
        slower: None,
        losses: Vec::new(),
        totals: stat_changes(&before, &after),
    }
}

/// Like score_of, but never hides the copy for a bad trade.
fn copy_score_of(trial: Result<ItemTrial, PobError>, slot: &str) -> Score {
    let (before, after) = match fitting(trial, slot) {
        Ok(pair) => pair,
        Err(message) => return Score::CantScore { message },
    };
    Score::Upgrade {
        gain: Gain::between(&before, &after),
        flags: resist_flags(&before, &after),
        attribute_flags: attribute_flags(&before, &after),
        slower: None,
        losses: losses(&before, &after),
        totals: stat_changes(&before, &after),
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
