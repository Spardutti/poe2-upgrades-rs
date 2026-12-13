use super::*;
use crate::pob::{BuildStats, SlotTrial};

fn stats(dps: f64) -> BuildStats {
    BuildStats {
        combined_dps: dps,
        life: 591.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp: 619.0,
        spirit_unreserved: 0.0,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        attributes: crate::pob::Attributes::default(),
    }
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
    let Score::Upgrade { gain, flags, .. } = score_of(Ok(trial("Weapon 1", 1586.0)), "Weapon 1")
    else {
        panic!("expected an upgrade");
    };

    assert_eq!(
        ((gain.dps_pct * 100.0).round() / 100.0, gain.ehp_pct, flags),
        (2.26, 0.0, vec![])
    );
}

#[test]
fn weapon_1_trial_with_dps_1551_to_1087_is_not_upgrade_dps_loss_too_big() {
    assert_eq!(
        score_of(Ok(trial("Weapon 1", 1087.0)), "Weapon 1"),
        Score::NotUpgrade {
            reason: HideReason::DpsLossTooBig
        }
    );
}

#[test]
fn ring_trial_without_a_ring_1_entry_is_cant_score_does_not_fit_ring_1() {
    assert_eq!(
        score_of(Ok(trial("Ring 2", 1600.0)), "Ring 1"),
        Score::CantScore {
            message: "does not fit Ring 1".to_owned()
        }
    );
}

#[test]
fn pob_could_not_read_the_item_is_cant_score_with_that_message() {
    let error = PobError::Pob("PoB could not read the item".to_owned());

    assert_eq!(
        score_of(Err(error), "Weapon 1"),
        Score::CantScore {
            message: "PoB could not calculate the build: PoB could not read the item".to_owned()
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
    } = score_of(Ok(short), "Weapon 1")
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
