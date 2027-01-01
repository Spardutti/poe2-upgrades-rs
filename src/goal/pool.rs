use super::total::{item_total, line_total};
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{BuildStats, PobError, PobWorker, SlotItem};
use crate::trade::{Currency, Listing, Progress, Rates};
use crate::upgrade::Gain;

/// One way to fill a slot; every change is against your build as it is now.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub slot: String,
    /// None keeps what you wear there.
    pub listing: Option<Listing>,
    pub adds: f64,
    /// Fire, cold and lightning gained, before the cap.
    pub resists: [f64; 3],
    /// Free spirit gained.
    pub spirit: f64,
    /// In divines; None when its currency has no known rate.
    pub price: Option<f64>,
    pub gain: Gain,
}

#[derive(Debug)]
pub struct PoolJob<'a> {
    pub current: &'a BuildXml,
    pub slot: &'a str,
    pub template: &'a str,
    pub listings: Vec<Listing>,
    pub rates: Option<&'a Rates>,
}

/// One PoB trial per listing, each with its own runes; listings PoB cannot read or place are left out.
pub fn fill_pool(
    worker: &PobWorker,
    job: PoolJob<'_>,
    mut progress: impl FnMut(Progress),
) -> Result<Vec<Candidate>, PobError> {
    let total = job.listings.len();
    let mut pool = Vec::with_capacity(total);
    for (at, listing) in job.listings.iter().enumerate() {
        pool.extend(tried(worker, &job, listing)?);
        progress(Progress {
            scored: at + 1,
            total,
        });
    }
    Ok(pool)
}

/// Keeping the item you wear changes nothing and costs nothing.
pub fn worn_candidate(slot: &str, worn: Option<&SlotItem>, wanted: &str) -> Candidate {
    Candidate {
        slot: slot.to_owned(),
        listing: None,
        adds: worn.map_or(0.0, |item| item_total(item, wanted)),
        resists: [0.0; 3],
        spirit: 0.0,
        price: Some(0.0),
        gain: Gain {
            dps_pct: 0.0,
            ehp_pct: 0.0,
            res_points: 0.0,
        },
    }
}

/// None for an item PoB cannot read or place; a PoB that stopped or hung is an error, not a bad item.
fn tried(
    worker: &PobWorker,
    job: &PoolJob<'_>,
    listing: &Listing,
) -> Result<Option<Candidate>, PobError> {
    let Ok(item) = parse_item_text(&listing.item_text) else {
        return Ok(None);
    };
    let trial = worker.try_item(job.current.clone(), item).recv();
    let trial = match trial.unwrap_or(Err(PobError::WorkerGone)) {
        Ok(trial) => trial,
        Err(PobError::UnreadableItem | PobError::Pob(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    let fit = trial.slots.iter().find(|fit| fit.slot == job.slot);
    Ok(fit.map(|fit| candidate(job, listing, &trial.before, &fit.stats)))
}

fn candidate(
    job: &PoolJob<'_>,
    listing: &Listing,
    yours: &BuildStats,
    after: &BuildStats,
) -> Candidate {
    let lines = listing
        .enchants
        .iter()
        .chain(&listing.runes)
        .chain(&listing.implicits)
        .chain(&listing.explicits);
    Candidate {
        slot: job.slot.to_owned(),
        adds: line_total(lines, job.template),
        resists: std::array::from_fn(|at| after.uncapped_res[at] - yours.uncapped_res[at]),
        spirit: after.spirit_unreserved - yours.spirit_unreserved,
        price: listing
            .price
            .as_ref()
            .and_then(|price| job.rates?.convert(price, Currency::Divine)),
        gain: Gain::between(yours, after),
        listing: Some(listing.clone()),
    }
}
