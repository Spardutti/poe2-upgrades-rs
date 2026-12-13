use super::Gain;
use serde::Serialize;

/// A shown listing's gain and its price in the currency the user picked; None when no rate is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
    pub gain: Gain,
    pub price: Option<f64>,
    /// Slower than your boots: never Best, may still be Cheapest.
    pub slower: bool,
}

/// Index into the candidates for each label; None when no candidate gains that stat.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Labels {
    pub best_dps: Option<usize>,
    pub best_ehp: Option<usize>,
    pub cheapest_dps: Option<usize>,
    pub cheapest_ehp: Option<usize>,
}

/// Best = biggest gain from a listing that is not slower; Cheapest = most gain per price, skipping unknown or zero prices; ties keep the first.
pub fn pick_labels(candidates: &[Candidate]) -> Labels {
    let dps = |c: &Candidate| c.gain.dps_pct;
    let ehp = |c: &Candidate| c.gain.ehp_score();
    Labels {
        best_dps: top(candidates, |c| best_gain(c, dps(c))),
        best_ehp: top(candidates, |c| best_gain(c, ehp(c))),
        cheapest_dps: top(candidates, |c| per_price(dps(c), c.price)),
        cheapest_ehp: top(candidates, |c| per_price(ehp(c), c.price)),
    }
}

fn best_gain(candidate: &Candidate, gain: f64) -> Option<f64> {
    (!candidate.slower && gain > 0.0).then_some(gain)
}

fn per_price(gain: f64, price: Option<f64>) -> Option<f64> {
    let price = price.filter(|p| *p > 0.0)?;
    (gain > 0.0).then(|| gain / price)
}

fn top(candidates: &[Candidate], score: impl Fn(&Candidate) -> Option<f64>) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, candidate) in candidates.iter().enumerate() {
        let Some(value) = score(candidate) else {
            continue;
        };
        if best.is_none_or(|(_, top)| value > top) {
            best = Some((index, value));
        }
    }
    best.map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(dps_pct: f64, ehp_pct: f64, price: Option<f64>) -> Candidate {
        Candidate {
            gain: Gain {
                dps_pct,
                ehp_pct,
                res_points: 0.0,
            },
            price,
            slower: false,
        }
    }

    #[test]
    fn dps_gains_5_12_8_give_best_dps_to_index_1() {
        let list = [
            listing(5.0, 0.0, Some(1.0)),
            listing(12.0, 0.0, Some(1.0)),
            listing(8.0, 0.0, Some(1.0)),
        ];

        assert_eq!(pick_labels(&list).best_dps, Some(1));
    }

    #[test]
    fn ehp_10_for_5_and_30_for_50_give_cheapest_ehp_0_and_best_ehp_1() {
        let list = [
            listing(0.0, 10.0, Some(5.0)),
            listing(0.0, 30.0, Some(50.0)),
        ];

        let labels = pick_labels(&list);

        assert_eq!((labels.cheapest_ehp, labels.best_ehp), (Some(0), Some(1)));
    }

    #[test]
    fn two_dps_gains_of_10_give_best_dps_to_the_first() {
        let list = [listing(10.0, 0.0, Some(1.0)), listing(10.0, 0.0, Some(1.0))];

        assert_eq!(pick_labels(&list).best_dps, Some(0));
    }

    #[test]
    fn no_ehp_gain_anywhere_leaves_best_ehp_none() {
        let list = [listing(10.0, 0.0, Some(1.0)), listing(5.0, -1.0, Some(1.0))];

        assert_eq!(pick_labels(&list).best_ehp, None);
    }

    #[test]
    fn unknown_price_is_skipped_for_cheapest_dps() {
        let list = [listing(50.0, 0.0, None), listing(5.0, 0.0, Some(10.0))];

        assert_eq!(pick_labels(&list).cheapest_dps, Some(1));
    }

    #[test]
    fn zero_price_is_skipped_for_cheapest_dps() {
        let list = [listing(50.0, 0.0, Some(0.0)), listing(5.0, 0.0, Some(10.0))];

        assert_eq!(pick_labels(&list).cheapest_dps, Some(1));
    }

    fn slower(candidate: Candidate) -> Candidate {
        Candidate {
            slower: true,
            ..candidate
        }
    }

    #[test]
    fn slower_dps_20_and_kept_speed_dps_10_give_best_dps_to_index_1() {
        let list = [
            slower(listing(20.0, 0.0, Some(1.0))),
            listing(10.0, 0.0, Some(1.0)),
        ];

        assert_eq!(pick_labels(&list).best_dps, Some(1));
    }

    #[test]
    fn only_slower_candidates_leave_best_ehp_none() {
        assert_eq!(
            pick_labels(&[slower(listing(0.0, 20.0, Some(1.0)))]).best_ehp,
            None
        );
    }

    #[test]
    fn slower_dps_10_for_1_still_wins_cheapest_dps() {
        let list = [
            slower(listing(10.0, 0.0, Some(1.0))),
            listing(10.0, 0.0, Some(5.0)),
        ];

        assert_eq!(pick_labels(&list).cheapest_dps, Some(0));
    }

    fn with_res(candidate: Candidate, res_points: f64) -> Candidate {
        Candidate {
            gain: Gain {
                res_points,
                ..candidate.gain
            },
            ..candidate
        }
    }

    #[test]
    fn ehp_10_and_ehp_5_with_20_res_points_give_best_ehp_to_index_1() {
        let list = [
            listing(0.0, 10.0, Some(10.0)),
            with_res(listing(0.0, 5.0, Some(10.0)), 20.0),
        ];

        let labels = pick_labels(&list);

        assert_eq!((labels.best_ehp, labels.cheapest_ehp), (Some(1), Some(1)));
    }

    #[test]
    fn empty_list_gives_all_labels_none() {
        assert_eq!(pick_labels(&[]), Labels::default());
    }
}
