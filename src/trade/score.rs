use super::Listing;
use super::item_text::listing_item_text;
use super::move_speed::{SpeedDrop, speed_drop};
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{ItemTrial, PobError, PobWorker};
use crate::upgrade::{
    AttributeFlag, Gain, HideReason, ResistFlag, Verdict, attribute_flags, judge,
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
    },
    NotUpgrade {
        reason: HideReason,
    },
    CantScore {
        message: String,
    },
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
        score_of(trial.unwrap_or(Err(PobError::WorkerGone)), job.slot)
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

/// judge() on the trial's entry for slot; a PoB error or a listing that does not fit slot is CantScore.
fn score_of(trial: Result<ItemTrial, PobError>, slot: &str) -> Score {
    let trial = match trial {
        Ok(trial) => trial,
        Err(error) => {
            return Score::CantScore {
                message: error.to_string(),
            };
        }
    };
    let Some(fit) = trial.slots.iter().find(|fit| fit.slot == slot) else {
        return Score::CantScore {
            message: format!("does not fit {slot}"),
        };
    };
    match judge(&trial.before, &fit.stats) {
        Verdict::Shown { gain, flags } => Score::Upgrade {
            gain,
            flags,
            attribute_flags: attribute_flags(&trial.before, &fit.stats),
            slower: None,
        },
        Verdict::Hidden { reason } => Score::NotUpgrade { reason },
    }
}

#[cfg(test)]
#[path = "score_tests.rs"]
mod tests;
