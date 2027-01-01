use super::Candidate;
use super::shortlist::{id_of, shortlist, taken, worth};

/// Converted prices and added decimals can land a hair off the exact amount.
const ROUNDING: f64 = 1e-6;

/// What the changed slots must bring together, after the gear you keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Needs {
    pub total: f64,
    /// Least change in fire, cold and lightning; negative when you have some to spare.
    pub resists: [f64; 3],
    /// Least change in free spirit; negative when you have some to spare.
    pub spirit: f64,
    /// For the whole set, in divines.
    pub max_price: Option<f64>,
}

/// The likeliest sets, one candidate per pool, by summed gain; each meets needs and uses no listing twice.
pub fn combine<'a>(
    pools: &'a [Vec<Candidate>],
    needs: &Needs,
    keep: usize,
) -> Vec<Vec<&'a Candidate>> {
    let pools: Vec<Vec<&Candidate>> = pools.iter().map(|pool| shortlist(pool)).collect();
    let mut search = Search {
        rest: best_of_the_rest(&pools),
        pools,
        needs,
        keep,
        found: Vec::new(),
    };
    search.extend(&mut Vec::new());
    search.found.into_iter().map(|(_, set)| set).collect()
}

/// What sets are measured by: the goal, fire, cold, lightning, spirit, then worth.
type Sums = [f64; 6];

fn sums(candidate: &Candidate) -> Sums {
    let [fire, cold, lightning] = candidate.resists;
    [
        candidate.adds,
        fire,
        cold,
        lightning,
        candidate.spirit,
        worth(candidate),
    ]
}

fn plus(a: Sums, b: Sums) -> Sums {
    std::array::from_fn(|at| a[at] + b[at])
}

/// At each index, the most the pools from there on can still add, each sum on its own.
fn best_of_the_rest(pools: &[Vec<&Candidate>]) -> Vec<Sums> {
    let mut rest = vec![[0.0; 6]];
    for pool in pools.iter().rev() {
        let best = pool
            .iter()
            .map(|c| sums(c))
            .fold([f64::MIN; 6], |best, next| {
                std::array::from_fn(|at| best[at].max(next[at]))
            });
        rest.push(plus(best, rest[rest.len() - 1]));
    }
    rest.reverse();
    rest
}

#[derive(Debug)]
struct Search<'a, 'n> {
    pools: Vec<Vec<&'a Candidate>>,
    rest: Vec<Sums>,
    needs: &'n Needs,
    keep: usize,
    /// Best first, never longer than keep.
    found: Vec<(f64, Vec<&'a Candidate>)>,
}

impl<'a> Search<'a, '_> {
    fn extend(&mut self, set: &mut Vec<&'a Candidate>) {
        if self.hopeless(set) {
            return;
        }
        let depth = set.len();
        if depth == self.pools.len() {
            self.add(set);
            return;
        }
        for at in 0..self.pools[depth].len() {
            let candidate = self.pools[depth][at];
            if !taken(set, candidate) {
                set.push(candidate);
                self.extend(set);
                set.pop();
            }
        }
    }

    /// True when even the best of every pool still to come cannot save the set, or beat those found.
    fn hopeless(&self, set: &[&Candidate]) -> bool {
        let had = set.iter().map(|c| sums(c)).fold([0.0; 6], plus);
        let [total, fire, cold, lightning, spirit, worth] = plus(had, self.rest[set.len()]);
        let [need_fire, need_cold, need_lightning] = self.needs.resists;
        let short = [
            (total, self.needs.total),
            (fire, need_fire),
            (cold, need_cold),
            (lightning, need_lightning),
            (spirit, self.needs.spirit),
        ]
        .iter()
        .any(|(most, need)| most + ROUNDING < *need);
        let dear = self.needs.max_price.is_some_and(|max| {
            let prices: Option<f64> = set.iter().map(|c| c.price).sum();
            prices.is_none_or(|sum| sum > max + ROUNDING)
        });
        let beaten = self.found.len() == self.keep
            && self.found.last().is_some_and(|(worst, _)| worth <= *worst);
        short || dear || beaten
    }

    /// The build as it is, and the same listings on swapped hands, are not new sets.
    fn add(&mut self, set: &[&'a Candidate]) {
        let ids = listing_ids(set);
        if ids.is_empty() || self.found.iter().any(|(_, kept)| listing_ids(kept) == ids) {
            return;
        }
        let score = set.iter().map(|c| worth(c)).sum();
        let at = self.found.partition_point(|(kept, _)| *kept >= score);
        self.found.insert(at, (score, set.to_vec()));
        self.found.truncate(self.keep);
    }
}

fn listing_ids<'c>(set: &[&'c Candidate]) -> Vec<&'c str> {
    let mut ids: Vec<&str> = set.iter().filter_map(|c| id_of(c)).collect();
    ids.sort_unstable();
    ids
}

#[cfg(test)]
#[path = "combine_tests.rs"]
mod tests;
