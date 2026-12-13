use super::gain::{Gain, percent_change};
use super::res_points::res_points;
use super::resist::{ResistFlag, resist_flags};
use crate::pob::BuildStats;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum HideReason {
    SpiritShort,
    NotBetter,
    EhpLossTooBig,
    DpsLossTooBig,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Verdict {
    Hidden { reason: HideReason },
    Shown { gain: Gain, flags: Vec<ResistFlag> },
}

const DPS_PER_EHP_LOST: f64 = 3.0;
const EHP_PER_DPS_LOST: f64 = 10.0;

/// Hides a swap that leaves spirit short or trades badly (1% EHP needs 3% DPS, 1% DPS needs 10% EHP); flags resist drops.
pub fn judge(before: &BuildStats, after: &BuildStats) -> Verdict {
    let gain = Gain {
        dps_pct: percent_change(before.combined_dps, after.combined_dps),
        ehp_pct: percent_change(before.total_ehp, after.total_ehp),
        res_points: res_points(before, after),
    };
    match hide_reason(before, after, gain) {
        Some(reason) => Verdict::Hidden { reason },
        None => Verdict::Shown {
            gain,
            flags: resist_flags(before, after),
        },
    }
}

fn hide_reason(before: &BuildStats, after: &BuildStats, gain: Gain) -> Option<HideReason> {
    if spirit_short(before, after) {
        return Some(HideReason::SpiritShort);
    }
    bad_trade(gain)
}

/// Only a swap that makes spirit worse counts; a build already short stays judged on the rest.
fn spirit_short(before: &BuildStats, after: &BuildStats) -> bool {
    after.spirit_unreserved < 0.0 && after.spirit_unreserved < before.spirit_unreserved
}

fn bad_trade(
    Gain {
        dps_pct, ehp_pct, ..
    }: Gain,
) -> Option<HideReason> {
    if dps_pct == 0.0 && ehp_pct == 0.0 {
        Some(HideReason::NotBetter)
    } else if ehp_pct < 0.0 && dps_pct < -ehp_pct * DPS_PER_EHP_LOST {
        Some(HideReason::EhpLossTooBig)
    } else if dps_pct < 0.0 && ehp_pct < -dps_pct * EHP_PER_DPS_LOST {
        Some(HideReason::DpsLossTooBig)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> BuildStats {
        BuildStats {
            combined_dps: 1000.0,
            life: 600.0,
            fire_res: 75.0,
            cold_res: 75.0,
            lightning_res: 75.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit_unreserved: 0.0,
            missing_fire_res: 0.0,
            missing_cold_res: 0.0,
            missing_lightning_res: 0.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
            attributes: crate::pob::Attributes::default(),
        }
    }

    fn with(dps: f64, ehp: f64) -> BuildStats {
        BuildStats {
            combined_dps: dps,
            total_ehp: ehp,
            ..stats()
        }
    }

    fn hidden(reason: HideReason) -> Verdict {
        Verdict::Hidden { reason }
    }

    fn shown(dps_pct: f64, ehp_pct: f64) -> Verdict {
        Verdict::Shown {
            gain: Gain {
                dps_pct,
                ehp_pct,
                res_points: 0.0,
            },
            flags: vec![],
        }
    }

    #[test]
    fn spirit_unreserved_0_to_minus_1_is_hidden_as_spirit_short() {
        let after = BuildStats {
            combined_dps: 2000.0,
            spirit_unreserved: -1.0,
            ..stats()
        };

        assert_eq!(judge(&stats(), &after), hidden(HideReason::SpiritShort));
    }

    #[test]
    fn spirit_already_minus_5_staying_minus_5_is_not_hidden_for_spirit() {
        let before = BuildStats {
            spirit_unreserved: -5.0,
            ..stats()
        };
        let after = BuildStats {
            combined_dps: 1100.0,
            ..before
        };

        assert_eq!(judge(&before, &after), shown(10.0, 0.0));
    }

    #[test]
    fn no_change_in_dps_or_ehp_is_hidden_as_not_better() {
        assert_eq!(judge(&stats(), &stats()), hidden(HideReason::NotBetter));
    }

    #[test]
    fn dps_plus_15_with_ehp_minus_5_is_shown() {
        assert_eq!(judge(&stats(), &with(1150.0, 4750.0)), shown(15.0, -5.0));
    }

    #[test]
    fn dps_plus_14_with_ehp_minus_5_is_hidden_as_ehp_loss_too_big() {
        assert_eq!(
            judge(&stats(), &with(1140.0, 4750.0)),
            hidden(HideReason::EhpLossTooBig)
        );
    }

    #[test]
    fn ehp_plus_10_with_dps_minus_1_is_shown() {
        assert_eq!(judge(&stats(), &with(990.0, 5500.0)), shown(-1.0, 10.0));
    }

    #[test]
    fn ehp_plus_9_with_dps_minus_1_is_hidden_as_dps_loss_too_big() {
        assert_eq!(
            judge(&stats(), &with(990.0, 5450.0)),
            hidden(HideReason::DpsLossTooBig)
        );
    }

    #[test]
    fn dps_and_ehp_both_down_is_hidden_as_ehp_loss_too_big() {
        assert_eq!(
            judge(&stats(), &with(990.0, 4950.0)),
            hidden(HideReason::EhpLossTooBig)
        );
    }

    #[test]
    fn fire_dropping_below_cap_is_flagged_on_a_shown_item() {
        let after = BuildStats {
            combined_dps: 1100.0,
            fire_res: 70.0,
            missing_fire_res: 5.0,
            ..stats()
        };

        let Verdict::Shown { flags, .. } = judge(&stats(), &after) else {
            panic!("expected Shown");
        };
        assert_eq!(
            flags,
            [ResistFlag::DropsBelowCap(crate::upgrade::Element::Fire)]
        );
    }
}
