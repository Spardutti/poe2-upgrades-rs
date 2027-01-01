use super::GoalForm;
use super::{Candidate, worn_candidate, worn_total};
use crate::build::{BuildXml, decode_export_code, without_item};
use crate::pob::{BuildStats, GearSlot, PobError, PobWorker, SlotItem};
use crate::trade::{
    ModWeights, SlotItems, StatIndex, UniqueMode, WeighJob, Weighed, must_have_choices, start_item,
    weigh_mods,
};
use std::sync::mpsc::Receiver;

/// Your build read once: whole, and with every ticked slot empty.
#[derive(Debug)]
pub struct Builds {
    pub current: BuildXml,
    gear: Vec<GearSlot>,
    pub emptied: BuildXml,
    pub emptied_stats: BuildStats,
    /// What the gear outside the ticked slots adds to the goal.
    pub kept: f64,
}

/// What a slot's search starts from; weighed with every ticked slot empty, so resistances count.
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
        let emptied = without(&current, form.slots.iter())?;
        Ok(Self {
            emptied_stats: answer(worker.calc(emptied.clone()))?,
            kept: worn_total(&gear, &form.slots, &form.template),
            current,
            gear,
            emptied,
        })
    }

    /// Each pool starts with what you wear, so a set may leave a ticked slot alone.
    pub fn worn_pools(
        &self,
        worker: &PobWorker,
        form: &GoalForm,
    ) -> Result<Vec<Vec<Candidate>>, String> {
        let pool = |slot: &String| {
            let others = form.slots.iter().filter(|other| *other != slot);
            let only = answer(worker.calc(without(&self.current, others)?))?;
            let stats = (&self.emptied_stats, &only);
            let worn = self.worn(slot);
            Ok(vec![worn_candidate(slot, worn, &form.template, stats)])
        };
        form.slots.iter().map(pool).collect()
    }

    pub fn worn(&self, slot: &str) -> Option<&SlotItem> {
        worn_in(&self.gear, slot)
    }

    pub fn start(
        &self,
        worker: &PobWorker,
        stats: &StatIndex,
        slot: &str,
    ) -> Result<SlotStart, String> {
        let target = start_for(worker, &self.current, self.worn(slot), slot)?;
        let job = WeighJob {
            current: &self.emptied,
            slot,
            target: &target,
        };
        let (Weighed::Complete(weights) | Weighed::Partial(weights)) =
            weigh_mods(worker, stats, &job);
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

fn without<'s>(
    xml: &BuildXml,
    mut slots: impl Iterator<Item = &'s String>,
) -> Result<BuildXml, String> {
    slots
        .try_fold(xml.clone(), |xml, slot| without_item(xml, slot))
        .map_err(your_build)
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
