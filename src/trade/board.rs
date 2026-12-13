use super::hidden::HiddenCounts;
use super::move_speed::SpeedDrop;
use super::rates::Rates;
use super::score::Score;
use super::{Currency, Listing, Sort};
use crate::upgrade::{AttributeFlag, Candidate, Gain, Labels, ResistFlag, pick_labels};
use serde::Serialize;

/// An upgrade with its price in the board's currency; None when the rate or the price is unknown.
#[derive(Debug, PartialEq, Serialize)]
pub struct ScoredListing {
    pub listing: Listing,
    pub gain: Gain,
    pub flags: Vec<ResistFlag>,
    pub attribute_flags: Vec<AttributeFlag>,
    pub slower: Option<SpeedDrop>,
    pub price: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Unscored {
    pub listing: Listing,
    pub message: String,
}

/// Upgrades in search order, labels indexing into them, upgrades that lose resistance, how many were hidden for each reason, and what PoB could not score.
#[derive(Debug, PartialEq, Serialize)]
pub struct Board {
    pub currency: Currency,
    pub upgrades: Vec<ScoredListing>,
    pub labels: Labels,
    /// Upgrades that drop a resist off its cap or lose resist points overall; never labelled.
    pub loses_res: Vec<ScoredListing>,
    pub hidden: HiddenCounts,
    pub cant_score: Vec<Unscored>,
}

/// What the Trade tab shows after a search.
#[derive(Debug, PartialEq, Serialize)]
pub struct TradeReport {
    pub query_id: String,
    pub total: u32,
    pub sort: Sort,
    pub skipped_mods: Vec<String>,
    pub wait_secs: Option<u64>,
    pub board: Board,
}

pub fn build_board(
    scores: Vec<(Listing, Score)>,
    rates: Option<&Rates>,
    currency: Currency,
) -> Board {
    let mut board = Board {
        currency,
        upgrades: Vec::new(),
        labels: Labels::default(),
        loses_res: Vec::new(),
        hidden: HiddenCounts::default(),
        cant_score: Vec::new(),
    };
    for (listing, score) in scores {
        board.place(listing, score, rates);
    }
    board.labels = labels_for(&board.upgrades);
    board
}

impl Board {
    /// Upgrades go to upgrades or loses_res with their price in the board's currency; the rest are counted or kept.
    fn place(&mut self, listing: Listing, score: Score, rates: Option<&Rates>) {
        let (gain, flags, attribute_flags, slower) = match score {
            Score::Upgrade {
                gain,
                flags,
                attribute_flags,
                slower,
            } => (gain, flags, attribute_flags, slower),
            Score::NotUpgrade { reason } => return self.hidden.add(reason),
            Score::CantScore { message } => {
                return self.cant_score.push(Unscored { listing, message });
            }
        };
        let price = listing
            .price
            .as_ref()
            .and_then(|price| rates?.convert(price, self.currency));
        let group = if loses_res(&gain, &flags) {
            &mut self.loses_res
        } else {
            &mut self.upgrades
        };
        group.push(ScoredListing {
            listing,
            gain,
            flags,
            attribute_flags,
            slower,
            price,
        });
    }
}

fn loses_res(gain: &Gain, flags: &[ResistFlag]) -> bool {
    gain.res_points < 0.0
        || flags
            .iter()
            .any(|flag| matches!(flag, ResistFlag::DropsBelowCap(_)))
}

fn labels_for(upgrades: &[ScoredListing]) -> Labels {
    let candidates: Vec<Candidate> = upgrades
        .iter()
        .map(|upgrade| Candidate {
            gain: upgrade.gain,
            price: upgrade.price,
            slower: upgrade.slower.is_some(),
        })
        .collect();
    pick_labels(&candidates)
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "board_res_tests.rs"]
mod res_tests;
