use super::*;
use crate::pob::{BuildStats, SlotTrial};
use crate::upgrade::{Element, Stat};

fn stats(dps: f64) -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: dps,
        life: 591.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp: 619.0,
        spirit: 0.0,
        spirit_unreserved: 0.0,
        energy_shield: 0.0,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        attributes: crate::pob::Attributes::default(),
    }
}

fn hide_all(_: HideReason) -> bool {
    true
}

fn trial(slot: &str, dps_after: f64) -> ItemTrial {
    ItemTrial {
        before: stats(1551.0),
        slots: vec![SlotTrial {
            slot: slot.to_owned(),
            replacing: Some("Golem Mast, Pyrophyte Staff".to_owned()),
            stats: stats(dps_after),
        }],
    }
}

#[test]
fn weapon_1_trial_with_dps_1551_to_1586_is_an_upgrade_of_2_26_pct() {
    let Score::Upgrade { gain, flags, .. } =
        score_of(Ok(trial("Weapon 1", 1586.0)), "Weapon 1", hide_all)
    else {
        panic!("expected an upgrade");
    };

    assert_eq!(
        ((gain.dps_pct * 100.0).round() / 100.0, gain.ehp_pct, flags),
        (2.26, 0.0, vec![])
    );
}

#[test]
fn a_shown_listing_carries_its_dps_total_1551_to_1586() {
    let Score::Upgrade { totals, .. } =
        score_of(Ok(trial("Weapon 1", 1586.0)), "Weapon 1", hide_all)
    else {
        panic!("expected an upgrade");
    };

    let dps = &totals[0];
    assert_eq!((dps.before, dps.after, dps.change), (1551.0, 1586.0, 35.0));
}

#[test]
fn fire_7_to_20_on_a_shown_listing_carries_13_res_points() {
    let mut trial = trial("Weapon 1", 1586.0);
    (trial.before.fire_res, trial.before.missing_fire_res) = (7.0, 68.0);
    (
        trial.slots[0].stats.fire_res,
        trial.slots[0].stats.missing_fire_res,
    ) = (20.0, 55.0);

    let Score::Upgrade { gain, .. } = score_of(Ok(trial), "Weapon 1", hide_all) else {
        panic!("expected an upgrade");
    };

    assert_eq!(gain.res_points, 13.0);
}

#[test]
fn weapon_1_trial_with_dps_1551_to_1087_is_not_upgrade_dps_loss_too_big() {
    assert_eq!(
        score_of(Ok(trial("Weapon 1", 1087.0)), "Weapon 1", hide_all),
        Score::NotUpgrade {
            reason: HideReason::DpsLossTooBig
        }
    );
}

#[test]
fn dps_1551_to_1087_shows_with_that_loss_when_hides_says_no() {
    let Score::Upgrade { gain, .. } =
        score_of(Ok(trial("Weapon 1", 1087.0)), "Weapon 1", |_| false)
    else {
        panic!("expected the listing shown");
    };

    assert_eq!((gain.dps_pct * 100.0).round() / 100.0, -29.92);
}

#[test]
fn ring_trial_without_a_ring_1_entry_is_cant_score_does_not_fit_ring_1() {
    assert_eq!(
        score_of(Ok(trial("Ring 2", 1600.0)), "Ring 1", hide_all),
        Score::CantScore {
            message: "does not fit Ring 1".to_owned()
        }
    );
}

#[test]
fn unreadable_item_is_cant_score_with_the_unknown_base_message() {
    assert_eq!(
        score_of(Err(PobError::UnreadableItem), "Weapon 1", hide_all),
        Score::CantScore {
            message: "PoB does not know this item's base yet".to_owned()
        }
    );
}

#[test]
fn trial_needing_65_int_with_50_scores_upgrade_with_int_flag() {
    let mut short = trial("Weapon 1", 1586.0);
    short.slots[0].stats.attributes = crate::pob::Attributes {
        int: 50,
        req_int: 65,
        ..Default::default()
    };

    let Score::Upgrade {
        attribute_flags, ..
    } = score_of(Ok(short), "Weapon 1", hide_all)
    else {
        panic!("expected an upgrade");
    };

    assert_eq!(
        attribute_flags,
        [crate::upgrade::AttributeFlag {
            attribute: crate::upgrade::Attribute::Int,
            needs: 65,
            has: 50
        }]
    );
}

#[test]
fn unique_copy_losing_30_fire_res_below_cap_is_shown_with_that_loss() {
    let mut trial = trial("Belt", 1551.0);
    let after = &mut trial.slots[0].stats;
    (after.fire_res, after.missing_fire_res, after.total_ehp) = (45.0, 30.0, 500.0);

    let Score::Upgrade { flags, losses, .. } = copy_score_of(Ok(trial), "Belt") else {
        panic!("expected the copy shown");
    };

    let fire: Vec<(Stat, f64)> = losses.iter().map(|row| (row.stat, row.change)).collect();
    assert_eq!(
        (flags, fire),
        (
            vec![ResistFlag::DropsBelowCap(Element::Fire)],
            vec![(Stat::FireRes, -30.0)]
        )
    );
}

#[test]
fn unique_copy_in_the_wrong_slot_is_cant_score() {
    assert_eq!(
        copy_score_of(Ok(trial("Ring 2", 1551.0)), "Belt"),
        Score::CantScore {
            message: "does not fit Belt".to_owned()
        }
    );
}

#[path = "score_speed_tests.rs"]
mod speed;
