use crate::character_commands::read_target;
use crate::commands::wait;
use poe2_upgrades::build::{
    BuildXml, ResistPenalty, character_level, decode_export_code, without_item,
};
use poe2_upgrades::pob::{BuildStats, PobWorker};
use poe2_upgrades::trade::{
    BaseMode, Budget, Currency, ModWeights, Rates, SearchRequest, Sellers, UniqueMode,
    apply_unique_mode, item_move_speed, min_item_spirit, price_cap, spirit_gap, swap_base,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TradeForm {
    pub current_code: String,
    pub target_code: String,
    /// Your slot, scored in your build.
    pub slot: String,
    /// The target's slot to read the item from; differs from slot only for jewels.
    pub target_slot: String,
    pub target_item_set: Option<String>,
    pub league: String,
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
    pub keep_move_speed: bool,
    pub base: BaseMode,
    pub unique_mode: UniqueMode,
    /// A lower base the user agreed to search in place of the target's own.
    pub base_override: Option<String>,
    pub resist_penalty: Option<ResistPenalty>,
    /// Templates every listing must carry, saved per slot.
    pub must_have: Vec<String>,
    /// Templates no listing may carry, saved per slot.
    pub avoid: Vec<String>,
    /// Spirit this slot's swap must add, left over after an item picked in another slot.
    pub spirit_needed: Option<f64>,
    /// Score listings as if your slot were empty.
    pub ignore_equipped: bool,
}

pub fn check_budget(form: &TradeForm) -> Result<(), String> {
    if form
        .budget
        .is_some_and(|b| !(b.max.is_finite() && b.max > 0.0))
    {
        return Err("the max spend must be a number above 0".to_owned());
    }
    Ok(())
}

/// Both build codes decoded and the target's item read from form.slot.
pub async fn read_form(
    form: &TradeForm,
    worker: &PobWorker,
    rates: Option<&Rates>,
) -> Result<(BuildXml, SearchRequest), String> {
    let current = decode_export_code(&form.current_code)
        .map_err(|e| format!("your build: {e}"))?
        .with_resist_penalty(form.resist_penalty);
    let xml = read_target(&form.target_code, form.target_item_set.as_deref())?;
    let mut target = wait(worker.slot_item(xml, form.target_slot.clone()))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("the target build has nothing in {}", form.target_slot))?;
    apply_unique_mode(&mut target, form.unique_mode);
    if let Some(name) = &form.base_override {
        swap_base(&mut target, name).map_err(|e| e.to_string())?;
    }
    let request = SearchRequest {
        league: form.league.clone(),
        target,
        budget: form.budget.map(|budget| price_cap(budget, rates)),
        sellers: form.sellers,
        max_level: character_level(&current),
        min_move_speed: None,
        base: form.base,
        weights: ModWeights::default(),
        must_have: form.must_have.clone(),
        avoid: form.avoid.clone(),
        min_spirit: None,
    };
    Ok((current, request))
}

/// The build listings are scored against: yours, or yours with form.slot emptied.
pub fn scored_build(form: &TradeForm, current: &BuildXml) -> Result<BuildXml, String> {
    if !form.ignore_equipped {
        return Ok(current.clone());
    }
    without_item(current.clone(), &form.slot).map_err(|e| format!("your build: {e}"))
}

/// Your real build's stats when form.slot is emptied for scoring; None otherwise.
pub async fn worn_stats(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<BuildStats>, String> {
    if !form.ignore_equipped {
        return Ok(None);
    }
    let stats = wait(worker.calc(current.clone())).await;
    stats.map(Some).map_err(|e| format!("your build: {e}"))
}

/// PoB counts your main weapon set only, so a swap slot is listed, not scored.
pub fn is_swap(form: &TradeForm) -> bool {
    form.slot.ends_with(" Swap")
}

/// Your boots' movement speed when searching boots; empty boots count as 0.
pub async fn boots_speed(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<f64>, String> {
    if form.slot != "Boots" {
        return Ok(None);
    }
    let boots = wait(worker.slot_item(current.clone(), form.slot.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(Some(boots.as_ref().map_or(0.0, item_move_speed)))
}

/// Least spirit a listing must carry so the swap adds form.spirit_needed; None when no spirit is needed.
pub async fn min_spirit_for(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<Option<f64>, String> {
    let Some(needed) = form.spirit_needed else {
        return Ok(None);
    };
    let yours = wait(worker.slot_item(current.clone(), form.slot.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(Some(min_item_spirit(yours.as_ref(), needed)))
}

/// Spirit the target build reserves beyond your build's total.
pub async fn spirit_gap_for(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<f64, String> {
    let target = read_target(&form.target_code, form.target_item_set.as_deref())?;
    let target = wait(worker.calc(target))
        .await
        .map_err(|e| format!("target build: {e}"))?;
    let yours = wait(worker.calc(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(spirit_gap(&target, &yours))
}
