use crate::pob::BuildStats;

/// Sum of each resist's change in points below its cap; chaos is skipped under CI.
pub(crate) fn res_points(before: &BuildStats, after: &BuildStats) -> f64 {
    let elemental = (before.missing_fire_res - after.missing_fire_res)
        + (before.missing_cold_res - after.missing_cold_res)
        + (before.missing_lightning_res - after.missing_lightning_res);
    if after.chaos_immune {
        elemental
    } else {
        elemental + before.missing_chaos_res - after.missing_chaos_res
    }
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
            fire_res: 7.0,
            cold_res: 75.0,
            lightning_res: 80.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit: 0.0,
            spirit_unreserved: 30.0,
            energy_shield: 0.0,
            missing_fire_res: 68.0,
            missing_cold_res: 0.0,
            missing_lightning_res: 0.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
            uncapped_res: [0.0; 3],
            attributes: crate::pob::Attributes::default(),
        }
    }

    fn fire_7_to_20() -> BuildStats {
        BuildStats {
            fire_res: 20.0,
            missing_fire_res: 55.0,
            ..stats()
        }
    }

    #[test]
    fn uncapped_fire_7_to_20_is_13_points() {
        assert_eq!(res_points(&stats(), &fire_7_to_20()), 13.0);
    }

    #[test]
    fn capped_cold_75_to_70_is_minus_5_points() {
        let after = BuildStats {
            cold_res: 70.0,
            missing_cold_res: 5.0,
            ..stats()
        };

        assert_eq!(res_points(&stats(), &after), -5.0);
    }

    #[test]
    fn lightning_80_over_cap_to_76_is_0_points() {
        let after = BuildStats {
            lightning_res: 76.0,
            ..stats()
        };

        assert_eq!(res_points(&stats(), &after), 0.0);
    }

    #[test]
    fn fire_plus_13_and_cold_minus_5_sum_to_8_points() {
        let after = BuildStats {
            cold_res: 70.0,
            missing_cold_res: 5.0,
            ..fire_7_to_20()
        };

        assert_eq!(res_points(&stats(), &after), 8.0);
    }

    #[test]
    fn chaos_0_to_minus_20_without_ci_is_minus_20_points() {
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            ..stats()
        };

        assert_eq!(res_points(&stats(), &after), -20.0);
    }

    #[test]
    fn chaos_0_to_minus_20_with_ci_is_0_points() {
        let before = BuildStats {
            chaos_immune: true,
            uncapped_res: [0.0; 3],
            ..stats()
        };
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            ..before
        };

        assert_eq!(res_points(&before, &after), 0.0);
    }
}
