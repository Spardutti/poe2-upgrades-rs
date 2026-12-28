use super::gain::Gain;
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

/// Hides a swap that leaves spirit short or loses at least as many DPS and EHP percent as it gains; flags resist drops.
pub fn judge(before: &BuildStats, after: &BuildStats) -> Verdict {
    let gain = Gain::between(before, after);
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
    } else if dps_pct + ehp_pct > 0.0 {
        None
    } else {
        Some(bigger_drop(dps_pct, ehp_pct))
    }
}

/// Blames the stat that dropped by the bigger percent; a tie blames EHP.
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
