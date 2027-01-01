use super::*;
use crate::goal::test_candidate::{candidate, gaining};

fn needs(total: f64) -> Needs {
    Needs {
        total,
        resists: [0.0; 3],
        max_price: None,
    }
}

fn ids(sets: &[Vec<&Candidate>]) -> Vec<String> {
    sets.iter()
        .map(|set| {
            let ids: Vec<&str> = set.iter().map(|c| id_of(c).unwrap_or("worn")).collect();
            ids.join("+")
        })
        .collect()
}

#[test]
fn r1_rings_with_37_and_helmets_with_35_reach_72_and_37_with_34_does_not() {
    let pools = [
        vec![candidate("ring", "Ring 1", 37.0)],
        vec![
            candidate("helm35", "Helmet", 35.0),
            candidate("helm34", "Helmet", 34.0),
        ],
    ];

    assert_eq!(ids(&combine(&pools, &needs(72.0), 9)), ["ring+helm35"]);
}

#[test]
fn r2_a_ring_with_0_fire_pairs_only_with_a_helmet_that_has_the_19_fire_needed() {
    let fire = |id, fire| Candidate {
        resists: [fire, 0.0, 0.0],
        ..candidate(id, "Helmet", 35.0)
    };
    let pools = [
        vec![candidate("ring", "Ring 1", 37.0)],
        vec![fire("fire18", 18.0), fire("fire19", 19.0)],
    ];
    let needs = Needs {
        resists: [19.0, 0.0, 0.0],
        ..needs(72.0)
    };

    assert_eq!(ids(&combine(&pools, &needs, 9)), ["ring+fire19"]);
}

#[test]
fn r3_the_set_that_loses_5_comes_before_the_set_that_loses_11() {
    let pools = [vec![
        gaining(candidate("loses11", "Helmet", 1.0), -11.0),
        gaining(candidate("loses5", "Helmet", 1.0), -5.0),
    ]];

    assert_eq!(ids(&combine(&pools, &needs(1.0), 9)), ["loses5", "loses11"]);
}

#[test]
fn only_the_best_2_of_3_are_kept_when_2_are_asked_for() {
    let pools = [vec![
        gaining(candidate("c", "Helmet", 1.0), 1.0),
        gaining(candidate("a", "Helmet", 1.0), 3.0),
        gaining(candidate("b", "Helmet", 1.0), 2.0),
    ]];

    assert_eq!(ids(&combine(&pools, &needs(1.0), 2)), ["a", "b"]);
}

fn ring_for_6_and_helmet_for(price: Option<f64>) -> [Vec<Candidate>; 2] {
    let priced = |id, slot, price| Candidate {
        price,
        ..candidate(id, slot, 1.0)
    };
    [
        vec![priced("ring", "Ring 1", Some(6.0))],
        vec![priced("helm", "Helmet", price)],
    ]
}

fn set_count(helmet: Option<f64>, max_price: Option<f64>) -> usize {
    let needs = Needs {
        max_price,
        ..needs(1.0)
    };
    combine(&ring_for_6_and_helmet_for(helmet), &needs, 9).len()
}

#[test]
fn r5_a_ring_for_6_and_a_helmet_for_4_is_exactly_a_max_spend_of_10() {
    assert_eq!(set_count(Some(4.0), Some(10.0)), 1);
}

#[test]
fn r5_a_ring_for_6_and_a_helmet_for_5_is_over_a_max_spend_of_10() {
    assert_eq!(set_count(Some(5.0), Some(10.0)), 0);
}

#[test]
fn r5_a_listing_without_a_known_price_is_left_out_when_a_max_spend_is_set() {
    assert_eq!(set_count(None, Some(10.0)), 0);
}

#[test]
fn r5_a_listing_without_a_known_price_stays_when_there_is_no_max_spend() {
    assert_eq!(set_count(None, None), 1);
}

#[test]
fn r6_one_ring_listing_is_not_put_on_both_hands() {
    let pools = [
        vec![candidate("ring", "Ring 1", 1.0)],
        vec![candidate("ring", "Ring 2", 1.0)],
    ];

    assert_eq!(ids(&combine(&pools, &needs(2.0), 9)), Vec::<String>::new());
}

#[test]
fn r6_two_rings_on_swapped_hands_are_one_set() {
    let hand = |slot| vec![candidate("a", slot, 1.0), candidate("b", slot, 1.0)];

    assert_eq!(
        ids(&combine(&[hand("Ring 1"), hand("Ring 2")], &needs(2.0), 9)),
        ["a+b"]
    );
}

#[test]
fn r4_a_slot_may_keep_what_you_wear_but_not_every_slot() {
    let worn = |slot| Candidate {
        listing: None,
        ..candidate("", slot, 1.0)
    };
    let pools = [
        vec![worn("Boots")],
        vec![worn("Helmet"), candidate("helm", "Helmet", 1.0)],
    ];

    assert_eq!(ids(&combine(&pools, &needs(2.0), 9)), ["worn+helm"]);
}

#[test]
fn four_slots_of_100_listings_with_no_set_in_reach_end_quickly() {
    let pool = |slot: &str| -> Vec<Candidate> {
        (0..100)
            .map(|n| Candidate {
                resists: [f64::from(n % 50), f64::from((n * 7) % 50), 0.0],
                ..candidate(&format!("{slot}{n}"), slot, f64::from((n * 13) % 40))
            })
            .collect()
    };
    let needs = Needs {
        resists: [120.0, 120.0, 0.0],
        ..needs(150.0)
    };
    let started = std::time::Instant::now();

    combine(&["A", "B", "C", "D"].map(pool), &needs, 60);

    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}
