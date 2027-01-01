use crate::build::ResistPenalty;
use crate::trade::{Budget, Currency, Progress, Sellers};
use serde::{Deserialize, Serialize};

const MAX_SLOTS: usize = 4;

#[derive(Debug, Deserialize)]
pub struct GoalForm {
    pub current_code: String,
    pub resist_penalty: Option<ResistPenalty>,
    /// The mod's trade site template.
    pub template: String,
    pub total: f64,
    pub slots: Vec<String>,
    pub league: String,
    /// For the whole set.
    pub budget: Option<Budget>,
    pub currency: Currency,
    pub sellers: Sellers,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum GoalProgress {
    Slot { slot: String, progress: Progress },
    Sets { progress: Progress },
}

pub fn check_goal(form: &GoalForm) -> Result<(), String> {
    if !(form.total.is_finite() && form.total > 0.0) {
        return Err("the total must be a number above 0".to_owned());
    }
    if form.slots.is_empty() || form.slots.len() > MAX_SLOTS {
        return Err(format!("pick 1 to {MAX_SLOTS} slots"));
    }
    if form
        .budget
        .is_some_and(|b| !(b.max.is_finite() && b.max > 0.0))
    {
        return Err("the max spend must be a number above 0".to_owned());
    }
    Ok(())
}

#[cfg(test)]
#[path = "form_tests.rs"]
mod tests;
