use super::Candidate;
use crate::build::BuildXml;
use crate::pob::{PobError, PobWorker};
use crate::trade::{Currency, Listing, Progress, Rates};
use crate::upgrade::{AttributeFlag, Gain, StatChange};
use serde::Serialize;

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
    OutOfReach { most: f64, wait_secs: Option<u64> },
}

#[derive(Debug)]
pub struct SetJob<'a> {
    pub current: &'a BuildXml,
    pub sets: Vec<Vec<&'a Candidate>>,
    /// What the gear you keep adds to the goal.
    pub kept: f64,
    pub rates: Option<&'a Rates>,
    pub currency: Currency,
}

/// Each set worn whole in PoB; those that uncap a resistance or overspend your spirit go, then the best 3.
pub fn best_sets(
    _worker: &PobWorker,
    _job: SetJob<'_>,
    _progress: impl FnMut(Progress),
) -> Result<Vec<GoalSet>, PobError> {
    unimplemented!("stub: with_item for each item, calc, drop broken sets, sort by gain, take 3")
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "stub"]
    fn r2_a_set_that_leaves_cold_at_73_is_dropped() {}

    #[test]
    #[ignore = "stub"]
    fn r3_of_5_sets_the_3_that_lose_least_come_back_in_order() {}

    #[test]
    #[ignore = "stub"]
    fn r7_a_set_that_leaves_spirit_at_minus_10_is_dropped() {}
}
