use super::*;
use crate::trade::test_listing::listing;
use crate::upgrade::Element;

fn upgrade_with(ehp_pct: f64, res_points: f64, flags: Vec<ResistFlag>) -> Score {
    Score::Upgrade {
        gain: Gain {
            dps_pct: 0.0,
            ehp_pct,
            res_points,
        },
        flags,
        attribute_flags: Vec::new(),
        slower: None,
        charm_slots: None,
        losses: Vec::new(),
        totals: Vec::new(),
    }
}

#[test]
fn upgrade_flagged_drops_below_cap_fire_goes_to_loses_res_not_upgrades() {
    let flags = vec![ResistFlag::DropsBelowCap(Element::Fire)];
    let scores = vec![(listing("a"), upgrade_with(17.8, 10.0, flags))];

    let board = build_board(scores, None, Currency::Exalted);

    let ids: Vec<&str> = board
        .loses_res
        .iter()
        .map(|u| u.listing.id.as_str())
        .collect();
    assert_eq!((ids, board.upgrades.len()), (vec!["a"], 0));
}

#[test]
fn loses_res_listing_with_ehp_50_never_gets_best_ehp_over_upgrade_with_ehp_5() {
    let flags = vec![ResistFlag::LowersUncapped(Element::Cold)];
    let scores = vec![
        (listing("loses"), upgrade_with(50.0, -1.0, flags)),
        (listing("keeps"), upgrade_with(5.0, 0.0, Vec::new())),
    ];

    let board = build_board(scores, None, Currency::Exalted);

    let best = board
        .labels
        .best_ehp
        .map(|i| board.upgrades[i].listing.id.as_str());
    assert_eq!(best, Some("keeps"));
}

fn group_of(res_points: f64) -> (usize, usize) {
    let flags = vec![ResistFlag::LowersUncapped(Element::Cold)];
    let scores = vec![(listing("a"), upgrade_with(7.1, res_points, flags))];
    let board = build_board(scores, None, Currency::Exalted);
    (board.upgrades.len(), board.loses_res.len())
}

#[test]
fn lowers_uncapped_cold_with_plus_17_res_points_stays_an_upgrade() {
    assert_eq!(group_of(17.0), (1, 0));
}

#[test]
fn lowers_uncapped_cold_with_0_res_points_stays_an_upgrade() {
    assert_eq!(group_of(0.0), (1, 0));
}

#[test]
fn lowers_uncapped_cold_with_minus_1_res_point_goes_to_loses_res() {
    assert_eq!(group_of(-1.0), (0, 1));
}
