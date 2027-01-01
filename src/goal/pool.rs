use super::total::{item_lines, line_total, resist_totals};
use crate::build::{BuildXml, parse_item_text};
use crate::pob::{BuildStats, PobWorker, SlotItem};
use crate::trade::{Currency, Listing, Progress, Rates};
use crate::upgrade::Gain;

/// One way to fill a slot, with what it adds toward the goal and your resistances.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub slot: String,
    /// None keeps what you wear there.
    pub listing: Option<Listing>,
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
    worker: &PobWorker,
    job: PoolJob<'_>,
    mut progress: impl FnMut(Progress),
) -> Vec<Candidate> {
    let total = job.listings.len();
    let mut pool = Vec::with_capacity(total);
    for (at, listing) in job.listings.into_iter().enumerate() {
        if let Some(gain) = trial_gain(worker, job.emptied, job.slot, &listing) {
            pool.push(Candidate {
                slot: job.slot.to_owned(),
                adds: line_total(listing_lines(&listing), job.template),
                resists: resist_totals(listing_lines(&listing)),
                price: listing
                    .price
                    .as_ref()
                    .and_then(|price| job.rates?.convert(price, Currency::Divine)),
                gain,
                listing: Some(listing),
            });
        }
        progress(Progress {
            scored: at + 1,
            total,
        });
    }
    pool
}

/// Keeping the item you wear: it costs nothing, and kept is your build with only this slot still filled.
pub fn worn_candidate(
    slot: &str,
    worn: Option<&SlotItem>,
    wanted: &str,
    (emptied, kept): (&BuildStats, &BuildStats),
) -> Candidate {
    Candidate {
        slot: slot.to_owned(),
        listing: None,
        adds: worn.map_or(0.0, |item| line_total(item_lines(item), wanted)),
        resists: worn.map_or([0.0; 3], |item| {
            resist_totals(item_lines(item).collect::<Vec<_>>().into_iter())
        }),
        price: Some(0.0),
        gain: Gain::between(emptied, kept),
    }
}

fn trial_gain(
    worker: &PobWorker,
    emptied: &BuildXml,
    slot: &str,
    listing: &Listing,
) -> Option<Gain> {
    let item = parse_item_text(&listing.item_text).ok()?;
    let trial = worker.try_item(emptied.clone(), item).recv().ok()?.ok()?;
    let fit = trial.slots.iter().find(|fit| fit.slot == slot)?;
    Some(Gain::between(&trial.before, &fit.stats))
}

fn listing_lines(listing: &Listing) -> impl Iterator<Item = &String> + Clone {
    listing
        .enchants
        .iter()
        .chain(&listing.runes)
        .chain(&listing.implicits)
        .chain(&listing.explicits)
}
