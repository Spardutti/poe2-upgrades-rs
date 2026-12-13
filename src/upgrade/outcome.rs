use super::{StatChange, stat_changes};
use crate::pob::{BuildStats, ItemTrial};
use serde::Serialize;

/// What the screen shows after Calculate: the build's stats, or one table per slot.
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Stats { stats: BuildStats },
    Trial { slots: Vec<SlotChanges> },
}

/// One slot the item fits, the item it replaces, and the stat rows before and after.
#[derive(Debug, PartialEq, Serialize)]
pub struct SlotChanges {
    pub slot: String,
    pub replacing: Option<String>,
    pub rows: Vec<StatChange>,
}

/// One SlotChanges per slot in PoB's order, rows from stat_changes(before, slot stats).
pub fn trial_outcome(trial: ItemTrial) -> Outcome {
    let slots = trial
        .slots
        .into_iter()
        .map(|slot| SlotChanges {
            rows: stat_changes(&trial.before, &slot.stats),
            slot: slot.slot,
            replacing: slot.replacing,
        })
        .collect();
    Outcome::Trial { slots }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pob::SlotTrial;

    fn stats(life: f64) -> BuildStats {
        BuildStats {
            combined_dps: 1550.75,
            life,
            fire_res: 7.0,
            cold_res: -6.0,
            lightning_res: -24.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit_unreserved: 30.0,
            missing_fire_res: 68.0,
            missing_cold_res: 81.0,
            missing_lightning_res: 99.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
            attributes: crate::pob::Attributes::default(),
        }
    }

    fn slot(name: &str, life: f64) -> SlotTrial {
        SlotTrial {
            slot: name.to_owned(),
            replacing: None,
            stats: stats(life),
        }
    }

    fn slots_of(outcome: Outcome) -> Vec<SlotChanges> {
        let Outcome::Trial { slots } = outcome else {
            panic!("expected Trial, got {outcome:?}");
        };
        slots
    }

    #[test]
    fn ring_1_replacing_vermillion_ring_keeps_both_names() {
        let trial = ItemTrial {
            before: stats(591.0),
            slots: vec![SlotTrial {
                replacing: Some("Vermillion Ring".to_owned()),
                ..slot("Ring 1", 650.0)
            }],
        };

        let slots = slots_of(trial_outcome(trial));

        assert_eq!(
            (slots[0].slot.as_str(), slots[0].replacing.as_deref()),
            ("Ring 1", Some("Vermillion Ring"))
        );
    }

    #[test]
    fn life_591_before_and_650_in_the_slot_is_a_change_of_59() {
        let trial = ItemTrial {
            before: stats(591.0),
            slots: vec![slot("Ring 1", 650.0)],
        };

        let slots = slots_of(trial_outcome(trial));

        assert_eq!(slots[0].rows[1].change, 59.0);
    }

    #[test]
    fn slots_ring_1_then_ring_2_stay_in_that_order() {
        let trial = ItemTrial {
            before: stats(591.0),
            slots: vec![slot("Ring 1", 600.0), slot("Ring 2", 610.0)],
        };

        let names: Vec<String> = slots_of(trial_outcome(trial))
            .into_iter()
            .map(|slot| slot.slot)
            .collect();

        assert_eq!(names, ["Ring 1", "Ring 2"]);
    }

    #[test]
    fn trial_serializes_with_kind_trial() {
        let outcome = trial_outcome(ItemTrial {
            before: stats(591.0),
            slots: vec![],
        });

        let json = serde_json::to_value(&outcome).unwrap();

        assert_eq!(json, serde_json::json!({ "kind": "trial", "slots": [] }));
    }
}
