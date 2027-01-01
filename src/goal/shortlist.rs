use super::Candidate;

/// Four slots of this many still mix in seconds; more could take hours.
const SHORTLIST: usize = 80;

/// The most the pools can add up to with no listing used twice.
pub fn most_total(pools: &[Vec<Candidate>]) -> f64 {
    let tops: Vec<Vec<&Candidate>> = pools
        .iter()
        .map(|pool| best_by(pool, pools.len(), &|c| c.adds))
        .collect();
    most_from(&tops, &mut Vec::new())
}

fn most_from<'a>(tops: &[Vec<&'a Candidate>], used: &mut Vec<&'a Candidate>) -> f64 {
    let Some(pool) = tops.get(used.len()) else {
        return used.iter().map(|c| c.adds).sum();
    };
    let mut most = f64::MIN;
    for candidate in pool {
        if !taken(used, candidate) {
            used.push(candidate);
            most = most.max(most_from(tops, used));
            used.pop();
        }
    }
    most
}

/// Best first; a long pool keeps its worthiest half, then the best for each thing a set can lack.
pub(super) fn shortlist(pool: &[Candidate]) -> Vec<&Candidate> {
    let mut kept = best_by(pool, SHORTLIST / 2, &worth);
    let lacks: [&dyn Fn(&Candidate) -> f64; 5] = [
        &|c| c.adds,
        &|c| c.resists[0],
        &|c| c.resists[1],
        &|c| c.resists[2],
        &|c| c.spirit,
    ];
    for lack in lacks {
        let more = best_by(pool, SHORTLIST / 10, lack);
        kept.extend(
            more.into_iter()
                .filter(|c| !kept.iter().any(|k| same(k, c)))
                .collect::<Vec<_>>(),
        );
    }
    let worn = pool.iter().filter(|c| c.listing.is_none());
    kept.extend(
        worn.filter(|_| !kept.iter().any(|k| k.listing.is_none()))
            .collect::<Vec<_>>(),
    );
    kept.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    kept
}

fn best_by<'a>(
    pool: &'a [Candidate],
    count: usize,
    by: &dyn Fn(&Candidate) -> f64,
) -> Vec<&'a Candidate> {
    let mut sorted: Vec<&Candidate> = pool.iter().collect();
    sorted.sort_by(|a, b| by(b).total_cmp(&by(a)));
    sorted.truncate(count);
    sorted
}

pub(super) fn worth(candidate: &Candidate) -> f64 {
    candidate.gain.dps_pct + candidate.gain.ehp_pct
}

pub(super) fn taken(set: &[&Candidate], candidate: &Candidate) -> bool {
    candidate.listing.is_some() && set.iter().any(|used| same(used, candidate))
}

fn same(a: &Candidate, b: &Candidate) -> bool {
    id_of(a) == id_of(b)
}

pub(super) fn id_of(candidate: &Candidate) -> Option<&str> {
    candidate
        .listing
        .as_ref()
        .map(|listing| listing.id.as_str())
}

#[cfg(test)]
#[path = "shortlist_tests.rs"]
mod tests;
