use super::{ListedReport, TradeError, TradeReport};
use crate::pob::{BaseChoice, Rarity, SlotItem};
use serde::Serialize;

/// The scored board, or a question about searching a lower base.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SearchReply {
    Done(Box<TradeReport>),
    LowerBase(LowerBaseOffer),
    Listed(Box<ListedReport>),
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LowerBaseOffer {
    pub base: String,
    pub needs: u8,
    pub level: u8,
    pub lower: BaseChoice,
}

/// Ties go to the first base listed.
pub(crate) fn lower_base(target: &SlotItem, level: u8) -> Option<BaseChoice> {
    target
        .same_kind_bases
        .iter()
        .filter(|base| base.level <= level)
        .rev()
        .max_by_key(|base| base.level)
        .cloned()
}

/// Only a name from the target's own same_kind_bases is accepted; the old base's implicits go.
pub fn swap_base(target: &mut SlotItem, name: &str) -> Result<(), TradeError> {
    if target.rarity == Rarity::Unique {
        return Err(TradeError::UniqueKeepsBase);
    }
    let base = target
        .same_kind_bases
        .iter()
        .find(|base| base.name == name)
        .ok_or_else(|| TradeError::NotSameKind(name.to_owned()))?;
    target.base_level = base.level;
    target.base = base.name.clone();
    target.implicits.clear();
    Ok(())
}

#[cfg(test)]
#[path = "lower_base_tests.rs"]
mod tests;
