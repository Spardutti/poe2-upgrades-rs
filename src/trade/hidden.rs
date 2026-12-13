use crate::upgrade::HideReason;
use serde::Serialize;

/// How many listings each hide reason kept off the board.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct HiddenCounts {
    pub spirit_short: usize,
    pub not_better: usize,
    pub ehp_loss_too_big: usize,
    pub dps_loss_too_big: usize,
}

impl HiddenCounts {
    pub(crate) fn add(&mut self, reason: HideReason) {
        let count = match reason {
            HideReason::SpiritShort => &mut self.spirit_short,
            HideReason::NotBetter => &mut self.not_better,
            HideReason::EhpLossTooBig => &mut self.ehp_loss_too_big,
            HideReason::DpsLossTooBig => &mut self.dps_loss_too_big,
        };
        *count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_better_twice_and_ehp_loss_once_give_0_2_1_0() {
        let mut counts = HiddenCounts::default();

        counts.add(HideReason::NotBetter);
        counts.add(HideReason::EhpLossTooBig);
        counts.add(HideReason::NotBetter);

        assert_eq!(
            counts,
            HiddenCounts {
                spirit_short: 0,
                not_better: 2,
                ehp_loss_too_big: 1,
                dps_loss_too_big: 0,
            }
        );
    }

    #[test]
    fn serializes_with_the_four_keys_the_web_side_reads() {
        let json = serde_json::to_value(HiddenCounts::default()).unwrap();

        assert_eq!(
            json,
            serde_json::json!({
                "spirit_short": 0,
                "not_better": 0,
                "ehp_loss_too_big": 0,
                "dps_loss_too_big": 0,
            })
        );
    }

    #[test]
    fn spirit_short_and_dps_loss_once_each_give_1_0_0_1() {
        let mut counts = HiddenCounts::default();

        counts.add(HideReason::SpiritShort);
        counts.add(HideReason::DpsLossTooBig);

        assert_eq!(
            counts,
            HiddenCounts {
                spirit_short: 1,
                not_better: 0,
                ehp_loss_too_big: 0,
                dps_loss_too_big: 1,
            }
        );
    }
}
