use super::*;
use crate::goal::test_candidate::{candidate, gaining};

#[test]
fn r10_the_most_two_rings_reach_does_not_count_one_listing_twice() {
    let hand = |slot| vec![candidate("big", slot, 60.0), candidate("small", slot, 30.0)];

    assert_eq!(most_total(&[hand("Ring 1"), hand("Ring 2")]), 90.0);
}

#[test]
fn r10_the_most_a_ring_and_a_helmet_reach_is_the_best_of_each() {
    let pools = [
        vec![
            candidate("a", "Ring 1", 10.0),
            candidate("b", "Ring 1", 37.0),
        ],
        vec![candidate("c", "Helmet", 35.0)],
    ];

    assert_eq!(most_total(&pools), 72.0);
}

/// 200 helmets that gain 200, 199 … 1, none with resistance or the goal.
fn long_pool() -> Vec<Candidate> {
    (1..=200)
        .map(|n| gaining(candidate(&format!("h{n}"), "Helmet", 0.0), f64::from(n)))
        .collect()
}

#[test]
fn a_long_pool_keeps_its_least_worthy_helmet_when_only_that_one_has_the_goal() {
    let mut pool = long_pool();
    pool[0].adds = 35.0;

    let kept = shortlist(&pool);

    assert_eq!(kept.last().and_then(|c| id_of(c)), Some("h1"));
}

#[test]
fn a_long_pool_keeps_what_you_wear() {
    let mut pool = long_pool();
    pool[0].listing = None;
    pool[0].resists = [-50.0; 3];
    pool[0].spirit = -50.0;
    pool[0].adds = -1.0;

    let kept = shortlist(&pool);

    assert!(kept.iter().any(|c| c.listing.is_none()));
}

#[test]
fn a_long_pool_is_cut_to_at_most_90() {
    assert!(shortlist(&long_pool()).len() <= 90);
}
