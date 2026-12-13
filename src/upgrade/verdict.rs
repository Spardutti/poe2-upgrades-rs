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
    } else if dps_pct < 0.0 && ehp_pct < 0.0 {
        Some(bigger_drop(dps_pct, ehp_pct))
    } else if ehp_pct < 0.0 && dps_pct < -ehp_pct * DPS_PER_EHP_LOST {
        Some(HideReason::EhpLossTooBig)
    } else if dps_pct < 0.0 && ehp_pct < -dps_pct * EHP_PER_DPS_LOST {
        Some(HideReason::DpsLossTooBig)
    } else {
        None
    }
}

/// Both fell: blame the stat that dropped by the bigger percent; a tie blames EHP.
fn bigger_drop(dps_pct: f64, ehp_pct: f64) -> HideReason {
    if dps_pct < ehp_pct {
        HideReason::DpsLossTooBig
    } else {
        HideReason::EhpLossTooBig
    }
}

#[cfg(test)]
#[path = "verdict_tests.rs"]
mod tests;
