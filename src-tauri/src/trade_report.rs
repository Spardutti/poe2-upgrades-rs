use poe2_upgrades::pob::{Rarity, SlotItem};
use poe2_upgrades::trade::{
    Board, Currency, Listing, LowerBaseOffer, Rates, Score, ScoreMode, SearchOutcome, SearchReply,
    TradeError, TradeReport, build_board, build_copies_board,
};

pub(crate) fn board_for(
    mode: ScoreMode,
    scores: Vec<(Listing, Score)>,
    (rates, currency): (Option<&Rates>, Currency),
) -> Board {
    match mode {
        ScoreMode::Upgrades => build_board(scores, rates, currency),
        ScoreMode::UniqueCopies => build_copies_board(scores, rates, currency),
    }
}

pub(crate) fn score_mode(target: &SlotItem) -> ScoreMode {
    match target.rarity {
        Rarity::Unique => ScoreMode::UniqueCopies,
        _ => ScoreMode::Upgrades,
    }
}

pub(crate) fn report_of(found: SearchOutcome, board: Board, unique: Option<String>) -> TradeReport {
    TradeReport {
        query_id: found.query_id,
        total: found.total,
        sort: found.sort,
        skipped_mods: found.skipped_mods,
        wait_secs: found.wait_secs,
        unique,
        spirit_gap: None,
        empty_slot: false,
        board,
    }
}

pub(crate) fn offer_or_error(error: TradeError) -> Result<SearchReply, String> {
    match error {
        TradeError::BaseAboveLevel {
            base,
            needs,
            level,
            lower: Some(lower),
        } => Ok(SearchReply::LowerBase(LowerBaseOffer {
            base,
            needs,
            level,
            lower,
        })),
        other => Err(other.to_string()),
    }
}
