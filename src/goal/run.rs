use super::builds::{Builds, SlotStart, your_build};
use super::{
    Candidate, GoalReply, GoalSet, Needs, PoolJob, RESIST_GOAL, SetJob, best_sets, combine,
    fill_pool,
};
use super::{GoalForm, GoalProgress};
use crate::build::character_level;
use crate::pob::PobWorker;
use crate::trade::{
    BaseMode, Listing, MinSum, Progress, Rates, ResistNeeds, SearchRequest, StatIndex, TradeApi,
    TradeError, cheapest_with_sum, item_move_speed, price_cap, run_search, within_cap,
};

/// Shares of an even split each listing must bring: first a loose one, then a strict one when no set worked.
const ROUNDS: [f64; 2] = [0.8, 1.2];
const SETS_TRIED: usize = 60;

#[derive(Debug)]
pub struct GoalRun<'a, Api> {
    pub worker: &'a PobWorker,
    pub api: &'a Api,
    pub stats: &'a StatIndex,
    pub rates: Option<&'a Rates>,
    pub form: &'a GoalForm,
}

impl<Api: TradeApi> GoalRun<'_, Api> {
    pub fn reply(&self, on_progress: &dyn Fn(GoalProgress)) -> Result<GoalReply, String> {
        let builds = Builds::read(self.worker, self.form)?;
        let mut pools = builds.worn_pools(self.worker, self.form)?;
        let start = |slot: &String| {
            on_progress(searching(slot));
            builds.start(self.worker, self.stats, slot)
        };
        let starts = self.form.slots.iter().map(start);
        let starts = starts.collect::<Result<Vec<SlotStart>, String>>()?;
        let mut wait_secs = None;
        let mut sets = Vec::new();
        for share in ROUNDS {
            for (start, pool) in starts.iter().zip(&mut pools) {
                if wait_secs.is_none() {
                    wait_secs = self.search_slot(&builds, (start, share), pool, on_progress)?;
                }
            }
            sets = self.sets_of(&builds, &pools, on_progress)?;
            if !sets.is_empty() || wait_secs.is_some() {
                break;
            }
        }
        let nothing_found = pools.iter().flatten().all(|c| c.listing.is_none());
        if let (Some(wait_secs), true) = (wait_secs, nothing_found) {
            return Err(TradeError::RateLimited { wait_secs }.to_string());
        }
        let most = builds.kept + pools.iter().map(|pool| most_added(pool)).sum::<f64>();
        if sets.is_empty() && most < self.form.total {
            return Ok(GoalReply::OutOfReach { most, wait_secs });
        }
        Ok(GoalReply::Found {
            sets,
            currency: self.form.currency,
            wait_secs,
        })
    }

    /// Adds the listings found for slot to pool; the wait in seconds when the site cut the search short.
    fn search_slot(
        &self,
        builds: &Builds,
        (start, share): (&SlotStart, f64),
        pool: &mut Vec<Candidate>,
        on_progress: &dyn Fn(GoalProgress),
    ) -> Result<Option<u64>, String> {
        let report = |progress| {
            let slot = start.slot.clone();
            on_progress(GoalProgress::Slot { slot, progress });
        };
        on_progress(searching(&start.slot));
        let request = self.request(builds, start, share);
        let mut searched = run_search(self.api, self.stats, &request);
        if matches!(searched, Err(TradeError::TooComplex)) {
            searched = cheapest_with_sum(self.api, self.stats, &request);
        }
        let mut found = match searched {
            Ok(found) => found,
            Err(TradeError::RateLimited { wait_secs }) => return Ok(Some(wait_secs)),
            Err(error) => return Err(format!("{}: {error}", start.slot)),
        };
        let known = |listing: &Listing| {
            let ids = pool.iter().filter_map(|c| c.listing.as_ref());
            ids.into_iter().any(|have| have.id == listing.id)
        };
        found
            .listings
            .retain(|listing| within_cap(listing, request.budget, self.rates) && !known(listing));
        let job = PoolJob {
            emptied: &builds.emptied,
            slot: &start.slot,
            template: &self.form.template,
            listings: found.listings,
            rates: self.rates,
        };
        pool.extend(fill_pool(self.worker, job, report));
        Ok(found.wait_secs)
    }

    fn request(&self, builds: &Builds, start: &SlotStart, share: f64) -> SearchRequest {
        let form = self.form;
        let even = (form.total - builds.kept) / form.slots.len() as f64;
        let worn = builds.worn(&start.slot).filter(|_| start.slot == "Boots");
        SearchRequest {
            league: form.league.clone(),
            target: start.target.clone(),
            budget: form.budget.map(|budget| price_cap(budget, self.rates)),
            sellers: form.sellers,
            max_level: character_level(&builds.current),
            min_move_speed: worn.map(item_move_speed).filter(|speed| *speed > 0.0),
            base: BaseMode::Similar,
            weights: start.weights.clone(),
            must_have: Vec::new(),
            avoid: Vec::new(),
            min_sum: (even > 0.0).then(|| MinSum {
                template: form.template.clone(),
                min: even * share,
            }),
            min_spirit: None,
            resist_needs: ResistNeeds::default(),
        }
    }

    fn sets_of(
        &self,
        builds: &Builds,
        pools: &[Vec<Candidate>],
        on_progress: &dyn Fn(GoalProgress),
    ) -> Result<Vec<GoalSet>, String> {
        let form = self.form;
        let bare = &builds.emptied_stats;
        let needs = Needs {
            total: form.total - builds.kept,
            resists: [bare.fire_res, bare.cold_res, bare.lightning_res]
                .map(|res| (RESIST_GOAL - res).max(0.0)),
            max_price: self.max_price()?,
        };
        let job = SetJob {
            current: &builds.current,
            sets: combine(pools, &needs, SETS_TRIED),
            kept: builds.kept,
            rates: self.rates,
            currency: form.currency,
        };
        best_sets(self.worker, job, |progress| {
            on_progress(GoalProgress::Sets { progress });
        })
        .map_err(your_build)
    }

    /// The max spend in divines; a set's prices cannot be added up without poe.ninja's rates.
    fn max_price(&self) -> Result<Option<f64>, String> {
        let Some(budget) = self.form.budget else {
            return Ok(None);
        };
        let rates = self.rates.ok_or(
            "poe.ninja's prices did not load, so a max spend cannot be checked; try again",
        )?;
        Ok(rates.divines(budget))
    }
}

fn searching(slot: &str) -> GoalProgress {
    GoalProgress::Slot {
        slot: slot.to_owned(),
        progress: Progress {
            scored: 0,
            total: 0,
        },
    }
}

fn most_added(pool: &[Candidate]) -> f64 {
    pool.iter().map(|c| c.adds).fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
