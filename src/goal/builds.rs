use super::GoalForm;
use super::{Candidate, worn_candidate, worn_total};
use crate::build::{BuildXml, decode_export_code};
use crate::pob::{BuildStats, GearSlot, PobError, PobWorker, SlotItem};
use crate::trade::{
    ModWeights, SlotItems, StatIndex, UniqueMode, WeighJob, WeightCache, must_have_choices,
    start_item, weigh_mods,
};
use std::sync::mpsc::Receiver;

/// Your build read once.
#[derive(Debug)]
pub struct Builds {
    pub current: BuildXml,
    pub stats: BuildStats,
    gear: Vec<GearSlot>,
    /// What the gear outside the ticked slots adds to the goal.
    pub kept: f64,
}

/// What a slot's search starts from.
#[derive(Debug)]
pub struct SlotStart {
    pub slot: String,
    pub target: SlotItem,
    pub weights: ModWeights,
}

impl Builds {
    pub fn read(worker: &PobWorker, form: &GoalForm) -> Result<Self, String> {
        let current = decode_export_code(&form.current_code)
            .map_err(your_build)?
            .with_resist_penalty(form.resist_penalty);
        let gear = answer(worker.gear(current.clone()))?;
        Ok(Self {
            stats: answer(worker.calc(current.clone()))?,
            kept: worn_total(&gear, &form.slots, &form.template),
            current,
            gear,
        })
    }

    /// Each pool starts with what you wear, so a set may leave a ticked slot alone.
    pub fn worn_pools(&self, form: &GoalForm) -> Vec<Vec<Candidate>> {
        let pool = |slot: &String| vec![worn_candidate(slot, self.worn(slot), &form.template)];
        form.slots.iter().map(pool).collect()
    }

    pub fn worn(&self, slot: &str) -> Option<&SlotItem> {
        worn_in(&self.gear, slot)
    }

    pub fn start(
        &self,
        worker: &PobWorker,
        (stats, cache): (&StatIndex, &WeightCache),
        slot: &str,
    ) -> Result<SlotStart, String> {
        let target = start_for(worker, &self.current, self.worn(slot), slot)?;
        let job = WeighJob {
            current: &self.current,
            slot,
            target: &target,
        };
        let weights = cache.get_or_weigh(&job, || weigh_mods(worker, stats, &job));
        Ok(SlotStart {
            slot: slot.to_owned(),
            target,
            weights,
        })
    }
}

pub fn one_number_mods(
    worker: &PobWorker,
    code: &str,
    slots: &[String],
    stats: &StatIndex,
) -> Result<Vec<String>, String> {
    let current = decode_export_code(code).map_err(your_build)?;
    let gear = answer(worker.gear(current.clone()))?;
    let mut mods = Vec::new();
    for slot in slots {
        let start = start_for(worker, &current, worn_in(&gear, slot), slot)?;
        mods.extend(must_have_choices(worker, &start, stats).map_err(|e| e.to_string())?);
    }
    mods.retain(|template| template.matches('#').count() == 1);
    mods.sort();
    mods.dedup();
    Ok(mods)
}

/// The item you wear as a rare, or a plain base you can wear when the slot is empty.
fn start_for(
    worker: &PobWorker,
    current: &BuildXml,
    worn: Option<&SlotItem>,
    slot: &str,
) -> Result<SlotItem, String> {
    let items = SlotItems {
        worn: worn.cloned(),
        target: None,
    };
    if let Some(start) = start_item(items, slot, UniqueMode::Rares) {
        return Ok(start);
    }
    answer(worker.plain_item(current.clone(), slot.to_owned()))?
        .ok_or_else(|| format!("{slot} is empty, so there is nothing to start from"))
}

fn worn_in<'g>(gear: &'g [GearSlot], slot: &str) -> Option<&'g SlotItem> {
    gear.iter().find(|worn| worn.slot == slot)?.item.as_ref()
}

fn answer<T>(reply: Receiver<Result<T, PobError>>) -> Result<T, String> {
    reply
        .recv()
        .unwrap_or(Err(PobError::WorkerGone))
        .map_err(your_build)
}

pub fn your_build(error: impl std::fmt::Display) -> String {
    format!("your build: {error}")
}
