use crate::character_commands::read_optional_target;
use crate::commands::wait;
use crate::worn_item::search_start;
use poe2_upgrades::build::{
    BuildError, BuildXml, ResistPenalty, character_level, decode_export_code, without_item,
};
use poe2_upgrades::pob::{BuildStats, PobWorker};
use poe2_upgrades::trade::{
    BaseMode, Budget, Currency, ModWeights, Rates, ResistNeeds, SearchRequest, Sellers, UniqueMode,
    drop_granted_skills, price_cap, resist_needs, spirit_gap, swap_base,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TradeForm {
    pub current_code: String,
    pub target_code: String,
    /// Your slot, scored in your build.
    pub slot: String,
    /// The target's slot to read the item from; differs from slot only for jewels, None when it is empty.
    pub target_slot: Option<String>,
    pub target_item_set: Option<String>,
    pub league: String,
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
    pub keep_move_speed: bool,
    pub keep_resists: bool,
    /// Every listing must grant the skills the start item grants.
    pub keep_skills: bool,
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

pub fn read_current(form: &TradeForm) -> Result<BuildXml, String> {
    let current = decode_export_code(&form.current_code).map_err(|e| format!("your build: {e}"))?;
    Ok(current.with_resist_penalty(form.resist_penalty))
}

/// Your build decoded, and a search that starts from search_start's item.
pub async fn read_form(
    form: &TradeForm,
    worker: &PobWorker,
    rates: Option<&Rates>,
) -> Result<(BuildXml, SearchRequest), String> {
    let current = read_current(form)?;
    let mut target = search_start(form, &current, worker).await?;
    if let Some(name) = &form.base_override {
        swap_base(&mut target, name).map_err(|e| e.to_string())?;
    }
    if !form.keep_skills {
        drop_granted_skills(&mut target);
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
        min_sum: None,
        min_spirit: None,
        resist_needs: ResistNeeds::default(),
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

/// Resistances form.slot must bring to keep yours capped; none for a swap slot, a jewel socket or an unticked box.
pub async fn resist_needs_for(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<ResistNeeds, String> {
    if is_swap(form) || !form.keep_resists {
        return Ok(ResistNeeds::default());
    }
    let emptied = match without_item(current.clone(), &form.slot) {
        Err(BuildError::NoSlot(_)) => return Ok(ResistNeeds::default()),
        emptied => emptied.map_err(|e| format!("your build: {e}"))?,
    };
    let yours = wait(worker.calc(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    let emptied = wait(worker.calc(emptied))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(resist_needs(&yours, &emptied))
}

/// Spirit the target build reserves beyond your build's total; 0 without a target.
pub async fn spirit_gap_for(
    form: &TradeForm,
    current: &BuildXml,
    worker: &PobWorker,
) -> Result<f64, String> {
    let Some(target) = read_optional_target(&form.target_code, form.target_item_set.as_deref())?
    else {
        return Ok(0.0);
    };
    let target = wait(worker.calc(target))
        .await
        .map_err(|e| format!("target build: {e}"))?;
    let yours = wait(worker.calc(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    Ok(spirit_gap(&target, &yours))
}

#[cfg(test)]
#[path = "resist_needs_tests.rs"]
mod tests;
