use super::*;
use crate::gear::test_gear::stats;
use crate::goal::test_candidate::candidate;

fn resisting(fire: f64, cold: f64, lightning: f64) -> BuildStats {
    BuildStats {
        fire_res: fire,
        cold_res: cold,
        lightning_res: lightning,
        ..stats(1.0)
    }
}

fn spirit(free: f64) -> BuildStats {
    BuildStats {
        spirit_unreserved: free,
        ..stats(1.0)
    }
}

fn set(dps_pct: f64, ehp_pct: f64) -> GoalSet {
    GoalSet {
        items: Vec::new(),
        reached: 100.0,
        price: None,
        gain: Gain {
            dps_pct,
            ehp_pct,
            res_points: 0.0,
        },
        totals: Vec::new(),
        attribute_flags: Vec::new(),
        charm_slots: None,
    }
}

#[test]
fn r2_a_set_with_all_three_at_75_holds() {
    assert!(holds(&stats(1.0), &resisting(75.0, 75.0, 75.0)));
}

#[test]
fn r2_a_set_that_leaves_any_one_at_74_is_dropped() {
    let held = [
        resisting(74.0, 75.0, 75.0),
        resisting(75.0, 74.0, 75.0),
        resisting(75.0, 75.0, 74.0),
    ]
    .map(|after| holds(&stats(1.0), &after));

    assert_eq!(held, [false, false, false]);
}

#[test]
fn r7_a_set_that_leaves_spirit_at_minus_10_is_dropped() {
    assert!(!holds(&spirit(5.0), &spirit(-10.0)));
}

#[test]
fn r7_a_build_already_10_short_keeps_sets_that_make_it_no_worse() {
    let held = [-10.0, -11.0].map(|free| holds(&spirit(-10.0), &spirit(free)));

    assert_eq!(held, [true, false]);
}

#[test]
fn r3_of_5_sets_the_3_that_lose_least_come_back_in_order() {
    let sets = [
        (-20.0, 0.0),
        (-5.0, 1.0),
        (0.0, -9.0),
        (-30.0, 2.0),
        (3.0, -5.0),
    ];

    let best = top(sets.map(|(dps, ehp)| set(dps, ehp)).to_vec());

    let lost: Vec<f64> = best
        .iter()
        .map(|s| s.gain.dps_pct + s.gain.ehp_pct)
        .collect();
    assert_eq!(lost, [-2.0, -4.0, -9.0]);
}

#[test]
fn a_belt_with_1_charm_slot_in_place_of_2_is_marked() {
    let mut belt = candidate("belt", "Belt", 1.0);
    if let Some(listing) = &mut belt.listing {
        listing.implicits = vec!["Has 1 Charm Slot".to_owned()];
    }

    let change = CharmSlotChange {
        listing: 1,
        yours: 2,
    };
    assert_eq!(charm_slots(&[&belt], Some(2)), Some(change));
}

#[test]
fn a_set_without_a_belt_says_nothing_about_charm_slots() {
    assert_eq!(
        charm_slots(&[&candidate("ring", "Ring 1", 1.0)], Some(2)),
        None
    );
}
