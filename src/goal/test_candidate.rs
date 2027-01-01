use super::Candidate;
use crate::trade::test_listing::listing;
use crate::upgrade::Gain;

/// A listing that adds to the goal, costs 1 divine and changes nothing else.
pub(crate) fn candidate(id: &str, slot: &str, adds: f64) -> Candidate {
    Candidate {
        slot: slot.to_owned(),
        listing: Some(listing(id)),
        adds,
        resists: [0.0; 3],
        spirit: 0.0,
        price: Some(1.0),
        gain: Gain {
            dps_pct: 0.0,
            ehp_pct: 0.0,
            res_points: 0.0,
        },
    }
}

pub(crate) fn gaining(candidate: Candidate, dps_pct: f64) -> Candidate {
    Candidate {
        gain: Gain {
            dps_pct,
            ..candidate.gain
        },
        ..candidate
    }
}
