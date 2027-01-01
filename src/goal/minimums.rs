use super::{Candidate, most_total};

/// How much of an even split each listing must bring at first, when other slots can make up the rest.
const LOOSE_SHARE: f64 = 0.8;

pub(super) fn first_minimum(need: f64, slots: usize) -> f64 {
    let share = if slots == 1 { 1.0 } else { LOOSE_SHARE };
    need * share / slots as f64
}

/// Per slot, what is left when every other slot brings its best; None when the first round asked for no more.
pub(super) fn still_needed(need: f64, first: f64, pools: &[Vec<Candidate>]) -> Vec<Option<f64>> {
    let left = |at: usize| {
        let others: Vec<Vec<Candidate>> = [&pools[..at], &pools[at + 1..]].concat();
        need - most_total(&others)
    };
    (0..pools.len())
        .map(|at| Some(left(at)).filter(|left| *left > first))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::test_candidate::candidate;

    #[test]
    fn r1_one_slot_must_bring_it_all_and_each_of_2_slots_four_fifths_of_a_half() {
        assert_eq!(
            [first_minimum(50.0, 1), first_minimum(50.0, 2)],
            [50.0, 20.0]
        );
    }

    #[test]
    fn r1_round_2_asks_the_ring_for_what_the_best_helmet_leaves_and_skips_the_helmet() {
        let pools = [
            vec![candidate("ring", "Ring 1", 45.0)],
            vec![candidate("helm", "Helmet", 35.0)],
        ];

        assert_eq!(still_needed(84.0, 40.0, &pools), [Some(49.0), None]);
    }
}
