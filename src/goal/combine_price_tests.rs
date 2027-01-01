use super::*;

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
fn r5_a_max_spend_met_to_the_last_rounding_is_not_over() {
    let needs = Needs {
        max_price: Some(0.3),
        ..needs(1.0)
    };
    let priced = |id, slot, price| Candidate {
        price: Some(price),
        ..candidate(id, slot, 1.0)
    };
    let pools = [
        vec![priced("ring", "Ring 1", 0.1)],
        vec![priced("helm", "Helmet", 0.2)],
    ];

    assert_eq!(ids(&combine(&pools, &needs, 9)), ["ring+helm"]);
}
