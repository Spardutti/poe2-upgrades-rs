use super::Candidate;
use crate::trade::Listing;

/// What the changed slots must bring together, after the gear you keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Needs {
    pub total: f64,
    /// Fire, cold and lightning up to the cap.
    pub resists: [f64; 3],
    /// For the whole set, in divines.
    pub max_price: Option<f64>,
}

/// The likeliest sets, one candidate per pool, by summed gain; each meets needs and uses no listing twice.
pub fn combine<'a>(
    pools: &'a [Vec<Candidate>],
    needs: &Needs,
    keep: usize,
) -> Vec<Vec<&'a Candidate>> {
    let mut search = Search {
        pools: pools.iter().map(|pool| best_first(pool)).collect(),
        rest: best_of_the_rest(pools),
        needs,
        keep,
        found: Vec::new(),
    };
    search.extend(&mut Vec::new());
    search.found.into_iter().map(|(_, set)| set).collect()
}

fn best_first(pool: &[Candidate]) -> Vec<&Candidate> {
    let mut sorted: Vec<&Candidate> = pool.iter().collect();
    sorted.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    sorted
}

fn worth(candidate: &Candidate) -> f64 {
    candidate.gain.dps_pct + candidate.gain.ehp_pct
}

/// What sets are measured by: the goal, fire, cold, lightning, then worth.
type Sums = [f64; 5];

fn sums(candidate: &Candidate) -> Sums {
    let [fire, cold, lightning] = candidate.resists;
    [candidate.adds, fire, cold, lightning, worth(candidate)]
}

fn plus(a: Sums, b: Sums) -> Sums {
    std::array::from_fn(|at| a[at] + b[at])
}

/// At each index, the most the pools from there on can still add, each sum on its own.
fn best_of_the_rest(pools: &[Vec<Candidate>]) -> Vec<Sums> {
    let mut rest = vec![[0.0; 5]];
    for pool in pools.iter().rev() {
        let best = pool.iter().map(sums).fold([f64::MIN; 5], |best, next| {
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
            if !(candidate.listing.is_some() && set.iter().any(|used| same(used, candidate))) {
                set.push(candidate);
                self.extend(set);
                set.pop();
            }
        }
    }

    /// True when even the best of every pool still to come cannot save the set, or beat those found.
    fn hopeless(&self, set: &[&Candidate]) -> bool {
        let had = set.iter().map(|c| sums(c)).fold([0.0; 5], plus);
        let [total, fire, cold, lightning, worth] = plus(had, self.rest[set.len()]);
        let short = total < self.needs.total
            || [fire, cold, lightning]
                .iter()
                .zip(self.needs.resists)
                .any(|(most, need)| *most < need);
        let dear = self.needs.max_price.is_some_and(|max| {
            let prices: Option<f64> = set.iter().map(|c| c.price).sum();
            prices.is_none_or(|sum| sum > max)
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

fn same(a: &Candidate, b: &Candidate) -> bool {
    id_of(a) == id_of(b)
}

fn id_of(candidate: &Candidate) -> Option<&str> {
    candidate
        .listing
        .as_ref()
        .map(|listing: &Listing| listing.id.as_str())
}

fn listing_ids<'c>(set: &[&'c Candidate]) -> Vec<&'c str> {
    let mut ids: Vec<&str> = set.iter().filter_map(|c| id_of(c)).collect();
    ids.sort_unstable();
    ids
}

#[cfg(test)]
#[path = "combine_tests.rs"]
mod tests;
