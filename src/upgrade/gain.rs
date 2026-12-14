use super::res_points::res_points;
use crate::pob::BuildStats;
use serde::Serialize;

/// Percent change from the equipped item to the listing: 10.0 means +10%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Gain {
    pub dps_pct: f64,
    pub ehp_pct: f64,
    /// Resistance points moved toward the cap; negative when the listing loses them below it.
    pub res_points: f64,
}

const RES_POINT_PCT: f64 = 0.5;

impl Gain {
    pub fn between(before: &BuildStats, after: &BuildStats) -> Self {
        Self {
            dps_pct: percent_change(before.combined_dps, after.combined_dps),
            ehp_pct: percent_change(before.total_ehp, after.total_ehp),
            res_points: res_points(before, after),
        }
    }

    /// EHP gain plus 0.5% per resistance point: what Best EHP, Cheapest EHP and the EHP sort rank by.
    pub fn ehp_score(&self) -> f64 {
        self.ehp_pct + self.res_points * RES_POINT_PCT
    }
}

/// From a base of 0, any rise counts as +100%.
pub(crate) fn percent_change(before: f64, after: f64) -> f64 {
    if before > 0.0 {
        (after - before) * 100.0 / before
    } else if after > before {
        100.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dps_1000_to_1100_is_a_change_of_10() {
        assert_eq!(percent_change(1000.0, 1100.0), 10.0);
    }

    #[test]
    fn ehp_5000_to_4750_is_a_change_of_minus_5() {
        assert_eq!(percent_change(5000.0, 4750.0), -5.0);
    }

    #[test]
    fn rise_from_0_to_50_counts_as_100() {
        assert_eq!(percent_change(0.0, 50.0), 100.0);
    }

    fn gain(ehp_pct: f64, res_points: f64) -> Gain {
        Gain {
            dps_pct: 0.0,
            ehp_pct,
            res_points,
        }
    }

    #[test]
    fn ehp_10_with_20_res_points_scores_20() {
        assert_eq!(gain(10.0, 20.0).ehp_score(), 20.0);
    }

    #[test]
    fn ehp_5_with_minus_4_res_points_scores_3() {
        assert_eq!(gain(5.0, -4.0).ehp_score(), 3.0);
    }

    #[test]
    fn staying_at_0_is_a_change_of_0() {
        assert_eq!(percent_change(0.0, 0.0), 0.0);
    }
}
