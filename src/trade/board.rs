use super::charm_slots::CharmSlotChange;
use super::hidden::HiddenCounts;
use super::move_speed::SpeedDrop;
use super::rates::Rates;
use super::score::Score;
use super::{Currency, Listing, Sort};
use crate::upgrade::{AttributeFlag, Candidate, Gain, Labels, ResistFlag, StatChange, pick_labels};
use serde::Serialize;

/// An upgrade with its price in the board's currency; None when the rate or the price is unknown.
#[derive(Debug, PartialEq, Serialize)]
pub struct ScoredListing {
    pub listing: Listing,
    pub gain: Gain,
    pub flags: Vec<ResistFlag>,
    pub attribute_flags: Vec<AttributeFlag>,
    pub slower: Option<SpeedDrop>,
    pub charm_slots: Option<CharmSlotChange>,
    pub losses: Vec<StatChange>,
    pub totals: Vec<StatChange>,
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
    /// The unique's name when the search listed copies of the target's unique.
    pub unique: Option<String>,
    /// Spirit the target build reserves that yours lacks; None when nothing is missing.
    pub spirit_gap: Option<f64>,
    /// Scored against your build with nothing in the slot.
    pub empty_slot: bool,
    pub board: Board,
}

pub fn build_board(
    scores: Vec<(Listing, Score)>,
    rates: Option<&Rates>,
    currency: Currency,
) -> Board {
    let mut board = Board::empty(currency);
    for (listing, score) in scores {
        let Some(upgrade) = board.take(listing, score, rates) else {
            continue;
        };
        if loses_res(&upgrade.gain, &upgrade.flags) {
            board.loses_res.push(upgrade);
        } else {
            board.upgrades.push(upgrade);
        }
    }
    board.labels = labels_for(&board.upgrades);
    board
}

/// Every scored copy of the target's unique goes to upgrades, losses and all; none go to loses_res.
pub fn build_copies_board(
    scores: Vec<(Listing, Score)>,
    rates: Option<&Rates>,
    currency: Currency,
) -> Board {
    let mut board = Board::empty(currency);
    for (listing, score) in scores {
        if let Some(copy) = board.take(listing, score, rates) {
            board.upgrades.push(copy);
        }
    }
    board.labels = labels_for(&board.upgrades);
    board
}

impl Board {
    fn empty(currency: Currency) -> Self {
        Self {
            currency,
            upgrades: Vec::new(),
            labels: Labels::default(),
            loses_res: Vec::new(),
            hidden: HiddenCounts::default(),
            cant_score: Vec::new(),
        }
    }

    /// An Upgrade with its price in the board's currency; a hidden or unscored listing is recorded instead.
    fn take(
        &mut self,
        listing: Listing,
        score: Score,
        rates: Option<&Rates>,
    ) -> Option<ScoredListing> {
        let Score::Upgrade {
            gain,
            flags,
            attribute_flags,
            slower,
            charm_slots,
            losses,
            totals,
        } = score
        else {
            self.record(listing, score);
            return None;
        };
        let price = listing
            .price
            .as_ref()
            .and_then(|price| rates?.convert(price, self.currency));
        Some(ScoredListing {
            listing,
            gain,
            flags,
            attribute_flags,
            slower,
            charm_slots,
            losses,
            totals,
            price,
        })
    }

    fn record(&mut self, listing: Listing, score: Score) {
        match score {
            Score::NotUpgrade { reason } => self.hidden.add(reason),
            Score::CantScore { message } => self.cant_score.push(Unscored { listing, message }),
            Score::Upgrade { .. } => {}
        }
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

#[cfg(test)]
#[path = "board_copies_tests.rs"]
mod copies_tests;
