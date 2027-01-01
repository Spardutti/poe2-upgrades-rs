use super::builds::{Builds, SlotStart, your_build};
use super::minimums::{first_minimum, still_needed};
use super::{
    Candidate, GoalReply, GoalSet, Needs, PoolJob, RESIST_GOAL, SetJob, best_sets, combine,
    fill_pool, most_total,
};
use super::{GoalForm, GoalProgress};
use crate::build::character_level;
use crate::pob::PobWorker;
use crate::trade::{
    BaseMode, Listing, MinSum, Progress, Rates, ResistNeeds, SearchRequest, StatIndex, TradeApi,
    TradeError, WeightCache, cheapest_with_sum, item_charm_slots, item_move_speed, price_cap,
    run_search, within_cap,
};

/// The second round asks each slot for what the others cannot bring, whatever was found for them.
const ROUNDS: usize = 2;
const SETS_TRIED: usize = 60;

#[derive(Debug)]
pub struct GoalRun<'a, Api> {
    pub worker: &'a PobWorker,
    pub api: &'a Api,
    pub stats: &'a StatIndex,
    pub weights: &'a WeightCache,
    pub rates: Option<&'a Rates>,
    pub form: &'a GoalForm,
}

impl<Api: TradeApi> GoalRun<'_, Api> {
    pub fn reply(&self, on_progress: &dyn Fn(GoalProgress)) -> Result<GoalReply, String> {
        let builds = Builds::read(self.worker, self.form)?;
        let need = self.form.total - builds.kept;
        if need <= 0.0 {
            return Err(format!(
                "the gear in your other slots already reaches {}; ask for more",
                builds.kept
            ));
        }
        let max_price = self.max_price()?;
        let mut pools = builds.worn_pools(self.form);
        let start = |slot: &String| {
            on_progress(searching(slot));
            builds.start(self.worker, (self.stats, self.weights), slot)
        };
        let starts = self.form.slots.iter().map(start);
        let starts = starts.collect::<Result<Vec<SlotStart>, String>>()?;
        let first = first_minimum(need, starts.len());
        let mut minimums = vec![Some(first); starts.len()];
        let mut wait_secs = None;
        let mut sets = Vec::new();
        for _ in 0..ROUNDS {
            for ((start, pool), min) in starts.iter().zip(&mut pools).zip(&minimums) {
                if let (Some(min), None) = (min, wait_secs) {
                    wait_secs = self.search_slot(&builds, (start, *min), pool, on_progress)?;
                }
            }
            sets = self.sets_of(&builds, &pools, max_price, on_progress)?;
            if !sets.is_empty() || wait_secs.is_some() {
                break;
            }
            minimums = still_needed(need, first, &pools);
        }
        if let (Some(wait_secs), true) = (wait_secs, sets.is_empty()) {
            return Err(TradeError::RateLimited { wait_secs }.to_string());
        }
        let most = builds.kept + most_total(&pools);
        if sets.is_empty() && most < self.form.total {
            return Ok(GoalReply::OutOfReach { most });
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
        (start, min): (&SlotStart, f64),
        pool: &mut Vec<Candidate>,
        on_progress: &dyn Fn(GoalProgress),
    ) -> Result<Option<u64>, String> {
        let report = |progress| {
            let slot = start.slot.clone();
            on_progress(GoalProgress::Slot { slot, progress });
        };
        on_progress(searching(&start.slot));
        let request = self.request(builds, start, min);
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
            current: &builds.current,
            slot: &start.slot,
            template: &self.form.template,
            listings: found.listings,
            rates: self.rates,
        };
        pool.extend(fill_pool(self.worker, job, report).map_err(your_build)?);
        Ok(found.wait_secs)
    }

    fn request(&self, builds: &Builds, start: &SlotStart, min: f64) -> SearchRequest {
        let form = self.form;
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
            min_sum: Some(MinSum {
                template: form.template.clone(),
                min,
            }),
            min_spirit: None,
            resist_needs: ResistNeeds::default(),
        }
    }

    fn sets_of(
        &self,
        builds: &Builds,
        pools: &[Vec<Candidate>],
        max_price: Option<f64>,
        on_progress: &dyn Fn(GoalProgress),
    ) -> Result<Vec<GoalSet>, String> {
        let form = self.form;
        let yours = &builds.stats;
        let needs = Needs {
            total: form.total - builds.kept,
            resists: yours.uncapped_res.map(|res| RESIST_GOAL - res),
            spirit: -yours.spirit_unreserved.max(0.0),
            max_price,
        };
        let job = SetJob {
            current: &builds.current,
            sets: combine(pools, &needs, SETS_TRIED),
            kept: builds.kept,
            your_charm_slots: builds.worn("Belt").map(item_charm_slots),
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
        let unknown = || "poe.ninja has no price for that currency; pick another one".to_owned();
        rates.divines(budget).map(Some).ok_or_else(unknown)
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

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
