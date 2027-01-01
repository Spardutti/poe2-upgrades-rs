use super::*;
use crate::pob::SlotTrial;
use std::time::Duration;

fn ring_1_trial() -> ItemTrial {
    ItemTrial {
        fits: Vec::new(),
        before: stats(),
        slots: vec![SlotTrial {
            slot: "Ring 1".to_owned(),
            replacing: None,
            stats: stats(),
        }],
    }
}

#[test]
fn a_trial_fitting_ring_1_gives_its_stats() {
    assert_eq!(slot_fit(Ok(ring_1_trial()), "Ring 1"), Ok(Some(stats())));
}

#[test]
fn a_trial_with_no_fit_in_boots_gives_no_stats() {
    assert_eq!(slot_fit(Ok(ring_1_trial()), "Boots"), Ok(None));
}

#[test]
fn an_unreadable_item_gives_no_stats() {
    assert_eq!(slot_fit(Err(PobError::UnreadableItem), "Ring 1"), Ok(None));
}

#[test]
fn a_pob_timeout_is_a_pob_failure() {
    let timeout = PobError::Timeout {
        what: "a trial",
        after: Duration::from_secs(30),
    };

    assert_eq!(slot_fit(Err(timeout), "Ring 1"), Err(PobFailed));
}

#[test]
fn a_gone_worker_is_a_pob_failure() {
    assert_eq!(
        slot_fit(Err(PobError::WorkerGone), "Ring 1"),
        Err(PobFailed)
    );
}
