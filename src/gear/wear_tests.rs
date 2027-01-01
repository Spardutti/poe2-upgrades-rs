use super::*;
use crate::gear::test_gear::stats;
use crate::pob::SlotTrial;

fn trial(slots: &[&str]) -> Result<ItemTrial, PobError> {
    let fits = slots.iter().map(|slot| SlotTrial {
        slot: (*slot).to_owned(),
        replacing: None,
        stats: stats(1.0),
    });
    Ok(ItemTrial {
        before: stats(1.0),
        slots: fits.collect(),
    })
}

fn refusal(trial: Result<ItemTrial, PobError>, slot: &str) -> String {
    check_fit(trial, slot).unwrap_err().to_string()
}

#[test]
fn r1_a_ring_fits_ring_2() {
    assert!(check_fit(trial(&["Ring 1", "Ring 2"]), "Ring 2").is_ok());
}

#[test]
fn r2_a_ring_on_boots_says_it_does_not_go_in_boots() {
    assert_eq!(
        refusal(trial(&["Ring 1", "Ring 2"]), "Boots"),
        "this item does not go in Boots"
    );
}

#[test]
fn r3_an_unreadable_item_says_to_copy_it_in_the_game() {
    assert_eq!(
        refusal(Err(PobError::UnreadableItem), "Boots"),
        "this is not an item we can read; copy it in the game with Ctrl+C"
    );
}

#[test]
fn a_gone_worker_is_not_blamed_on_the_item() {
    assert_eq!(
        refusal(Err(PobError::WorkerGone), "Boots"),
        "the PoB worker thread stopped"
    );
}

#[test]
fn r9_a_staff_that_fits_weapon_1_fits_weapon_1_swap() {
    assert!(check_fit(trial(&["Weapon 1"]), "Weapon 1 Swap").is_ok());
}

#[test]
fn r9_a_helmet_on_the_swap_names_the_swap() {
    assert_eq!(
        refusal(trial(&["Helmet"]), "Weapon 1 Swap"),
        "this item does not go in Weapon 1 Swap"
    );
}
