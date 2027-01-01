use super::Candidate;
use crate::build::{BuildXml, parse_item_text, with_item};
use crate::pob::{BuildStats, PobError, PobWorker};
use crate::trade::{CharmSlotChange, Currency, Listing, Price, Progress, Rates, charm_slot_change};
use crate::upgrade::{AttributeFlag, Gain, StatChange, attribute_flags, stat_changes};
use serde::Serialize;

const SHOWN_SETS: usize = 3;
pub const RESIST_GOAL: f64 = 75.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SetItem {
    pub slot: String,
    pub listing: Listing,
    pub price: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GoalSet {
    pub items: Vec<SetItem>,
    /// The goal's total over all your gear with this set on.
    pub reached: f64,
    pub price: Option<f64>,
    pub gain: Gain,
    pub totals: Vec<StatChange>,
    pub attribute_flags: Vec<AttributeFlag>,
    pub charm_slots: Option<CharmSlotChange>,
}

/// wait_secs is set when the site cut the search short, so better sets may exist.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GoalReply {
    Found {
        sets: Vec<GoalSet>,
        currency: Currency,
        wait_secs: Option<u64>,
    },
    /// The most the found listings can add up to, before resistances and price are looked at.
    OutOfReach { most: f64 },
}

#[derive(Debug)]
pub struct SetJob<'a> {
    pub current: &'a BuildXml,
    pub sets: Vec<Vec<&'a Candidate>>,
    /// What the gear you keep adds to the goal.
    pub kept: f64,
    /// None when you wear no belt.
    pub your_charm_slots: Option<u32>,
    pub rates: Option<&'a Rates>,
    pub currency: Currency,
}

/// Each set worn whole in PoB; those that uncap a resistance or overspend your spirit go, then the best 3.
pub fn best_sets(
    worker: &PobWorker,
    job: SetJob<'_>,
    mut progress: impl FnMut(Progress),
) -> Result<Vec<GoalSet>, PobError> {
    let calc = |xml| worker.calc(xml).recv().unwrap_or(Err(PobError::WorkerGone));
    let yours = calc(job.current.clone())?;
    let total = job.sets.len();
    let mut scored = Vec::new();
    for (at, set) in job.sets.iter().enumerate() {
        if let Some(xml) = wearing(job.current, set) {
            let after = calc(xml)?;
            if holds(&yours, &after) {
                scored.push(goal_set(&job, set, &yours, &after));
            }
        }
        progress(Progress {
            scored: at + 1,
            total,
        });
    }
    Ok(top(scored))
}

/// None when your build has no such slot; fill_pool already left out what PoB cannot read.
fn wearing(current: &BuildXml, set: &[&Candidate]) -> Option<BuildXml> {
    set.iter()
        .filter_map(|c| Some((c.slot.as_str(), c.listing.as_ref()?)))
        .try_fold(current.clone(), |xml, (slot, listing)| {
            let item = parse_item_text(&listing.item_text).ok()?;
            with_item(xml, slot, &item).ok()
        })
}

fn holds(yours: &BuildStats, after: &BuildStats) -> bool {
    let capped = [after.fire_res, after.cold_res, after.lightning_res]
        .iter()
        .all(|res| *res >= RESIST_GOAL);
    let spirit = after.spirit_unreserved >= yours.spirit_unreserved.min(0.0);
    capped && spirit
}

fn goal_set(
    job: &SetJob<'_>,
    set: &[&Candidate],
    yours: &BuildStats,
    after: &BuildStats,
) -> GoalSet {
    let shown = |divines: Option<f64>| {
        let price = Price {
            amount: divines?,
            currency: "divine".to_owned(),
        };
        job.rates?.convert(&price, job.currency)
    };
    let items = set.iter().filter_map(|c| {
        Some(SetItem {
            slot: c.slot.clone(),
            listing: c.listing.clone()?,
            price: shown(c.price),
        })
    });
    GoalSet {
        items: items.collect(),
        reached: job.kept + set.iter().map(|c| c.adds).sum::<f64>(),
        price: shown(set.iter().map(|c| c.price).sum()),
        gain: Gain::between(yours, after),
        totals: stat_changes(yours, after),
        attribute_flags: attribute_flags(yours, after),
        charm_slots: charm_slots(set, job.your_charm_slots),
    }
}

fn charm_slots(set: &[&Candidate], yours: Option<u32>) -> Option<CharmSlotChange> {
    let belt = set.iter().find(|c| c.slot == "Belt")?;
    charm_slot_change(belt.listing.as_ref()?, yours?)
}

fn top(mut sets: Vec<GoalSet>) -> Vec<GoalSet> {
    let worth = |set: &GoalSet| set.gain.dps_pct + set.gain.ehp_pct;
    sets.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    sets.truncate(SHOWN_SETS);
    sets
}

#[cfg(test)]
#[path = "sets_tests.rs"]
mod tests;
