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

/// Upgrades in search order, labels indexing into them, how many were hidden, and what PoB could not score.
#[derive(Debug, PartialEq, Serialize)]
pub struct Board {
    pub currency: Currency,
    pub upgrades: Vec<ScoredListing>,
    pub labels: Labels,
    pub hidden: usize,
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
        hidden: 0,
        cant_score: Vec::new(),
    };
    for (listing, score) in scores {
        match score {
            Score::Upgrade {
                gain,
                flags,
                attribute_flags,
                slower,
            } => {
                let price = listing
                    .price
                    .as_ref()
                    .and_then(|price| rates?.convert(price, currency));
                board.upgrades.push(ScoredListing {
                    listing,
                    gain,
                    flags,
                    attribute_flags,
                    slower,
                    price,
                });
            }
            Score::NotUpgrade { .. } => board.hidden += 1,
            Score::CantScore { message } => board.cant_score.push(Unscored { listing, message }),
        }
    }
    board.labels = labels_for(&board.upgrades);
    board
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
