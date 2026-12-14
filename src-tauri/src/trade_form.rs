use crate::commands::wait;
use poe2_upgrades::build::{BuildXml, ResistPenalty, character_level, decode_export_code};
use poe2_upgrades::pob::PobWorker;
use poe2_upgrades::trade::{
    BaseMode, Budget, Currency, ModWeights, Rates, SearchRequest, Sellers, item_move_speed, price_cap,
    swap_base,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TradeForm {
    pub current_code: String,
    pub target_code: String,
    pub slot: String,
    pub league: String,
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
    pub keep_move_speed: bool,
    pub base: BaseMode,
    /// A lower base the user agreed to search in place of the target's own.
    pub base_override: Option<String>,
    pub resist_penalty: Option<ResistPenalty>,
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
    let xml = decode_export_code(&form.target_code).map_err(|e| format!("target build: {e}"))?;
    let mut target = wait(worker.slot_item(xml, form.slot.clone()))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("the target build has nothing in {}", form.slot))?;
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
    };
    Ok((current, request))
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
