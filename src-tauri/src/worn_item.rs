use crate::character_commands::read_optional_target;
use crate::commands::wait;
use crate::trade_form::{TradeForm, is_swap};
use poe2_upgrades::build::{BuildError, BuildXml, without_item};
use poe2_upgrades::pob::{PobWorker, SlotItem};
use poe2_upgrades::trade::{
    SlotItems, item_charm_slots, item_move_speed, min_item_spirit, spirit_to_keep, start_item,
};

#[derive(Debug)]
pub struct Worn {
    pub item: Option<SlotItem>,
    pub spirit_free: f64,
    /// Free spirit with form.slot emptied, read only when its granted skill may go.
    pub spirit_free_emptied: Option<f64>,
}

pub async fn read_worn(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Worn, String> {
    let item = your_item(form, current, worker).await?;
    let stats = wait(worker.calc(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    let spirit_free_emptied = if form.keep_skills {
        None
    } else {
        emptied_spirit(form, current, worker).await?
    };
    Ok(Worn {
        item,
        spirit_free: stats.spirit_unreserved,
        spirit_free_emptied,
    })
}

/// None for a jewel socket, which no granted skill sits in.
async fn emptied_spirit(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<f64>, String> {
    let emptied = match without_item(current.clone(), &form.slot) {
        Err(BuildError::NoSlot(_)) => return Ok(None),
        emptied => emptied.map_err(|e| format!("your build: {e}"))?,
    };
    let stats = wait(worker.calc(emptied))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(Some(stats.spirit_unreserved))
}

/// start_item for form.slot, or a plain base you can wear when both builds have nothing there.
pub async fn search_start(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<SlotItem, String> {
    let items = SlotItems {
        worn: your_item(form, current, worker).await?,
        target: target_item(form, worker).await?,
    };
    if let Some(start) = start_item(items, &form.slot, form.unique_mode) {
        return Ok(start);
    }
    wait(worker.plain_item(current.clone(), form.slot.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?
        .ok_or_else(|| format!("{} is empty, so there is nothing to start from", form.slot))
}

async fn your_item(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<SlotItem>, String> {
    wait(worker.slot_item(current.clone(), form.slot.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))
}

async fn target_item(form: &TradeForm, worker: &PobWorker) -> Result<Option<SlotItem>, String> {
    let target = read_optional_target(&form.target_code, form.target_item_set.as_deref())?;
    let (Some(xml), Some(slot)) = (target, form.target_slot.clone()) else {
        return Ok(None);
    };
    wait(worker.slot_item(xml, slot))
        .await
        .map_err(|e| format!("target build: {e}"))
}

/// Your boots' movement speed when searching boots; empty boots count as 0.
pub fn boots_speed(form: &TradeForm, worn: &Worn) -> Option<f64> {
    (form.slot == "Boots").then(|| worn.item.as_ref().map_or(0.0, item_move_speed))
}

/// Your belt's charm slots when searching belts; None when you wear no belt.
pub fn belt_charm_slots(form: &TradeForm, worn: &Worn) -> Option<u32> {
    let belt = worn.item.as_ref().filter(|_| form.slot == "Belt")?;
    Some(item_charm_slots(belt))
}

/// Least spirit a listing must carry: worn plus form.spirit_needed when typed, else what your skills need, less the skill you may drop; None on a swap slot.
pub fn min_spirit(form: &TradeForm, worn: &Worn) -> Option<f64> {
    match form.spirit_needed {
        Some(needed) => Some(min_item_spirit(worn.item.as_ref(), needed)),
        None if is_swap(form) => None,
        None => {
            let keep = spirit_to_keep(worn.item.as_ref(), worn.spirit_free)?;
            let without_skill = worn.spirit_free_emptied.map_or(keep, |free| -free);
            Some(keep.min(without_skill)).filter(|min| *min > 0.0)
        }
    }
}

#[cfg(test)]
#[path = "worn_item_tests.rs"]
mod tests;
