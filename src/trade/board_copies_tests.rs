use super::*;
use crate::trade::test_listing::listing;
use crate::upgrade::{Element, HideReason, Stat};

fn fire_drop() -> StatChange {
    StatChange {
        stat: Stat::FireRes,
        before: 75.0,
        after: 45.0,
        change: -30.0,
    }
}

fn copy_losing_fire() -> Score {
    Score::Upgrade {
        gain: Gain {
            dps_pct: 0.0,
            ehp_pct: -12.0,
            res_points: -30.0,
        },
        flags: vec![ResistFlag::DropsBelowCap(Element::Fire)],
        attribute_flags: Vec::new(),
        slower: None,
        charm_slots: None,
        losses: vec![fire_drop()],
        totals: vec![fire_drop()],
    }
}

#[test]
fn copies_board_keeps_a_copy_that_drops_fire_below_cap_in_upgrades() {
    let board = build_copies_board(
        vec![(listing("a"), copy_losing_fire())],
        None,
        Currency::Exalted,
    );

    let ids: Vec<&str> = board
        .upgrades
        .iter()
        .map(|u| u.listing.id.as_str())
        .collect();
    assert_eq!((ids, board.loses_res.len()), (vec!["a"], 0));
}

#[test]
fn copies_board_carries_the_losses_onto_the_listing() {
    let board = build_copies_board(
        vec![(listing("a"), copy_losing_fire())],
        None,
        Currency::Exalted,
    );

    assert_eq!(board.upgrades[0].losses, vec![fire_drop()]);
}

#[test]
fn copies_board_carries_the_totals_onto_the_listing() {
    let board = build_copies_board(
        vec![(listing("a"), copy_losing_fire())],
        None,
        Currency::Exalted,
    );

    assert_eq!(board.upgrades[0].totals, vec![fire_drop()]);
}

#[test]
fn copies_board_still_counts_a_hidden_score() {
    let hidden = Score::NotUpgrade {
        reason: HideReason::SpiritShort,
    };

    let board = build_copies_board(vec![(listing("a"), hidden)], None, Currency::Exalted);

    assert_eq!((board.upgrades.len(), board.hidden.spirit_short), (0, 1));
}
