use super::{Stat, StatChange, stat_changes};
use crate::pob::BuildStats;

/// Life and resistances that fall, in sidebar order; DPS is left to the gain line.
pub fn losses(before: &BuildStats, after: &BuildStats) -> Vec<StatChange> {
    stat_changes(before, after)
        .into_iter()
        .filter(|row| row.stat != Stat::CombinedDps && row.change < 0.0)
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
            combined_dps: 1000.0,
            life: 600.0,
            fire_res: 75.0,
            cold_res: 50.0,
            lightning_res: 75.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit: 0.0,
            spirit_unreserved: 0.0,
            energy_shield: 0.0,
            missing_fire_res: 0.0,
            missing_cold_res: 25.0,
            missing_lightning_res: 0.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
            uncapped_res: [0.0; 3],
            attributes: crate::pob::Attributes::default(),
        }
    }

    #[test]
    fn fire_res_75_to_45_is_one_loss_of_minus_30() {
        let after = BuildStats {
            fire_res: 45.0,
            ..stats()
        };

        let expected = vec![StatChange {
            stat: Stat::FireRes,
            before: 75.0,
            after: 45.0,
            change: -30.0,
        }];
        assert_eq!(losses(&stats(), &after), expected);
    }

    #[test]
    fn dps_1000_to_900_is_not_a_loss() {
        let after = BuildStats {
            combined_dps: 900.0,
            ..stats()
        };

        assert_eq!(losses(&stats(), &after), vec![]);
    }

    #[test]
    fn life_600_to_550_and_cold_res_50_to_40_come_life_first() {
        let after = BuildStats {
            life: 550.0,
            cold_res: 40.0,
            lightning_res: 80.0,
            ..stats()
        };

        let stats_lost: Vec<(Stat, f64)> = losses(&stats(), &after)
            .iter()
            .map(|row| (row.stat, row.change))
            .collect();
        assert_eq!(stats_lost, [(Stat::Life, -50.0), (Stat::ColdRes, -10.0)]);
    }
}
