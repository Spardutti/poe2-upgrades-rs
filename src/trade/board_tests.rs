use super::*;
use crate::trade::Price;
use crate::trade::test_listing::listing;
use crate::upgrade::HideReason;

fn upgrade(dps_pct: f64) -> Score {
    Score::Upgrade {
        gain: Gain {
            dps_pct,
            ehp_pct: 0.0,
            res_points: 0.0,
        },
        flags: Vec::new(),
        attribute_flags: Vec::new(),
        slower: None,
        charm_slots: None,
        losses: Vec::new(),
        totals: Vec::new(),
    }
}

fn priced(id: &str, amount: f64, currency: &str) -> Listing {
    Listing {
        price: Some(Price {
            amount,
            currency: currency.to_owned(),
        }),
        ..listing(id)
    }
}

fn rates() -> Rates {
    Rates::from_ninja_json(r#"{"lines":[{"id":"exalted","primaryValue":0.010765}]}"#).unwrap()
}

#[test]
fn two_upgrades_one_not_upgrade_one_cant_score_gives_2_1_1() {
    let scores = vec![
        (listing("a"), upgrade(5.0)),
        (
            listing("b"),
            Score::NotUpgrade {
                reason: HideReason::NotBetter,
            },
        ),
        (
            listing("c"),
            Score::CantScore {
                message: "x".to_owned(),
            },
        ),
        (listing("d"), upgrade(3.0)),
    ];

    let board = build_board(scores, None, Currency::Exalted);

    assert_eq!(
        (
            board.upgrades.len(),
            board.hidden.not_better,
            board.cant_score.len()
        ),
        (2, 1, 1)
    );
}

#[test]
fn upgrades_keep_the_search_order() {
    let scores = vec![(listing("a"), upgrade(1.0)), (listing("b"), upgrade(9.0))];

    let board = build_board(scores, None, Currency::Exalted);

    let ids: Vec<&str> = board
        .upgrades
        .iter()
        .map(|u| u.listing.id.as_str())
        .collect();
    assert_eq!(ids, ["a", "b"]);
}

#[test]
fn dps_5_for_1_exalted_and_dps_12_for_10_exalted_give_cheapest_dps_0_and_best_dps_1() {
    let scores = vec![
        (priced("a", 1.0, "exalted"), upgrade(5.0)),
        (priced("b", 10.0, "exalted"), upgrade(12.0)),
    ];

    let board = build_board(scores, Some(&rates()), Currency::Exalted);

    assert_eq!(
        (board.labels.cheapest_dps, board.labels.best_dps),
        (Some(0), Some(1))
    );
}

#[test]
fn price_1_divine_on_an_exalted_board_is_92_89() {
    let scores = vec![(priced("a", 1.0, "divine"), upgrade(5.0))];

    let board = build_board(scores, Some(&rates()), Currency::Exalted);

    let price = board.upgrades[0].price.unwrap();
    assert!((price - 92.89).abs() < 0.01, "got {price}");
}

#[test]
fn no_rates_leave_every_price_none_and_cheapest_labels_none() {
    let scores = vec![(priced("a", 1.0, "exalted"), upgrade(5.0))];

    let board = build_board(scores, None, Currency::Exalted);

    assert_eq!(
        (
            board.upgrades[0].price,
            board.labels.cheapest_dps,
            board.labels.best_dps
        ),
        (None, None, Some(0))
    );
}

#[test]
fn cant_score_keeps_the_message() {
    let scores = vec![(
        listing("a"),
        Score::CantScore {
            message: "does not fit Ring 1".to_owned(),
        },
    )];

    let board = build_board(scores, None, Currency::Exalted);

    assert_eq!(board.cant_score[0].message, "does not fit Ring 1");
}

const DROP: SpeedDrop = SpeedDrop {
    listing: 20.0,
    yours: 25.0,
};

fn slower_upgrade(dps_pct: f64) -> Score {
    Score::Upgrade {
        gain: Gain {
            dps_pct,
            ehp_pct: 0.0,
            res_points: 0.0,
        },
        flags: Vec::new(),
        attribute_flags: Vec::new(),
        slower: Some(DROP),
        charm_slots: None,
        losses: Vec::new(),
        totals: Vec::new(),
    }
}

#[test]
fn slower_upgrade_carries_its_drop_onto_the_board() {
    let board = build_board(
        vec![(listing("a"), slower_upgrade(5.0))],
        None,
        Currency::Exalted,
    );

    assert_eq!(board.upgrades[0].slower, Some(DROP));
}

#[test]
fn slower_upgrade_at_dps_9_loses_best_dps_to_dps_3() {
    let scores = vec![
        (listing("a"), slower_upgrade(9.0)),
        (listing("b"), upgrade(3.0)),
    ];

    let board = build_board(scores, None, Currency::Exalted);

    assert_eq!(board.labels.best_dps, Some(1));
}

#[test]
fn a_belt_with_fewer_charm_slots_keeps_best_dps_and_carries_the_change() {
    let change = CharmSlotChange {
        listing: 1,
        yours: 2,
    };
    let mut belt = upgrade(9.0);
    if let Score::Upgrade { charm_slots, .. } = &mut belt {
        *charm_slots = Some(change);
    }
    let scores = vec![(listing("a"), upgrade(3.0)), (listing("b"), belt)];

    let board = build_board(scores, None, Currency::Exalted);

    let best = &board.upgrades[board.labels.best_dps.unwrap()];
    assert_eq!(
        (best.listing.id.as_str(), best.charm_slots),
        ("b", Some(change))
    );
}
