use crate::build::BuildXml;
use crate::pob::PobWorker;
use crate::trade::{Listing, Progress, Rates};
use crate::upgrade::Gain;

/// One listing for one slot, with what it adds toward the goal and your resistances.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub slot: String,
    pub listing: Listing,
    pub adds: f64,
    /// Fire, cold and lightning.
    pub resists: [f64; 3],
    /// In divines; None when its currency has no known rate.
    pub price: Option<f64>,
    /// Against your build with every changed slot empty.
    pub gain: Gain,
}

#[derive(Debug)]
pub struct PoolJob<'a> {
    pub emptied: &'a BuildXml,
    pub slot: &'a str,
    pub template: &'a str,
    pub listings: Vec<Listing>,
    pub rates: Option<&'a Rates>,
}

/// One PoB trial per listing, each with its own runes; listings PoB cannot read or place are left out.
pub fn fill_pool(
    _worker: &PobWorker,
    _job: PoolJob<'_>,
    _progress: impl FnMut(Progress),
) -> Vec<Candidate> {
    unimplemented!("stub: try_item on item_text, then line_total for the goal and the resists")
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "stub"]
    fn r2_12_all_resistances_and_30_fire_is_42_fire_12_cold_12_lightning() {}

    #[test]
    #[ignore = "stub"]
    fn r2_25_fire_and_cold_resistances_counts_for_both() {}
}
