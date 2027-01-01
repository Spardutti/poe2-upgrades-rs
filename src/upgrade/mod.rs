use crate::pob::BuildStats;
use serde::Serialize;

mod attributes;
mod gain;
mod labels;
mod losses;
mod res_points;
mod resist;
mod verdict;

pub use attributes::{Attribute, AttributeFlag, attribute_flags};
pub use gain::Gain;
pub use labels::{Candidate, Labels, pick_labels};
pub use losses::losses;
pub(crate) use resist::resist_flags;
pub use resist::{Element, ResistFlag};
pub use verdict::{HideReason, Verdict, judge};

/// The sidebar numbers the window compares.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum Stat {
    CombinedDps,
    Life,
    EnergyShield,
    FireRes,
    ColdRes,
    LightningRes,
    ChaosRes,
    Spirit,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatChange {
    pub stat: Stat,
    pub before: f64,
    pub after: f64,
    pub change: f64,
}

/// One row per stat, in sidebar order: DPS, life, energy shield, fire, cold, lightning, chaos, spirit.
pub fn stat_changes(before: &BuildStats, after: &BuildStats) -> Vec<StatChange> {
    [
        (Stat::CombinedDps, before.combined_dps, after.combined_dps),
        (Stat::Life, before.life, after.life),
        (
            Stat::EnergyShield,
            before.energy_shield,
            after.energy_shield,
        ),
        (Stat::FireRes, before.fire_res, after.fire_res),
        (Stat::ColdRes, before.cold_res, after.cold_res),
        (
            Stat::LightningRes,
            before.lightning_res,
            after.lightning_res,
        ),
        (Stat::ChaosRes, before.chaos_res, after.chaos_res),
        (Stat::Spirit, before.spirit, after.spirit),
    ]
    .into_iter()
    .map(|(stat, before, after)| StatChange {
        stat,
        before,
        after,
        change: after - before,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> BuildStats {
        BuildStats {
            mana: 0.0,
            evasion: 0.0,
            armour: 0.0,
            movement_speed_mod: 1.0,
            combined_dps: 1550.75,
            life: 591.0,
            fire_res: 7.0,
            cold_res: -6.0,
            lightning_res: -24.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit: 0.0,
            spirit_unreserved: 30.0,
            energy_shield: 0.0,
            missing_fire_res: 68.0,
            missing_cold_res: 81.0,
            missing_lightning_res: 99.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
            uncapped_res: [0.0; 3],
            attributes: crate::pob::Attributes::default(),
        }
    }

    #[test]
    fn life_591_to_650_is_a_change_of_59() {
        let after = BuildStats {
            life: 650.0,
            ..stats()
        };

        let life = &stat_changes(&stats(), &after)[1];

        let expected = StatChange {
            stat: Stat::Life,
            before: 591.0,
            after: 650.0,
            change: 59.0,
        };
        assert_eq!(*life, expected);
    }

    #[test]
    fn rows_come_in_sidebar_order() {
        let order: Vec<Stat> = stat_changes(&stats(), &stats())
            .iter()
            .map(|row| row.stat)
            .collect();

        let expected = [
            Stat::CombinedDps,
            Stat::Life,
            Stat::EnergyShield,
            Stat::FireRes,
            Stat::ColdRes,
            Stat::LightningRes,
            Stat::ChaosRes,
            Stat::Spirit,
        ];
        assert_eq!(order, expected);
    }

    #[test]
    fn each_row_reads_its_own_stat() {
        let after = BuildStats {
            combined_dps: 2000.0,
            energy_shield: 136.0,
            fire_res: 30.0,
            cold_res: 10.0,
            lightning_res: 5.0,
            chaos_res: -10.0,
            spirit: 35.0,
            ..stats()
        };

        let changes: Vec<f64> = stat_changes(&stats(), &after)
            .iter()
            .map(|row| row.change)
            .collect();

        assert_eq!(changes, [449.25, 0.0, 136.0, 23.0, 16.0, 29.0, -10.0, 35.0]);
    }
}
