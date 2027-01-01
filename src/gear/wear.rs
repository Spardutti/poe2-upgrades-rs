use crate::build::{BuildError, BuildXml, ItemText, with_item};
use crate::pob::{ItemTrial, PobError, PobWorker};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WearError {
    #[error("this item does not go in {0}")]
    WrongSlot(String),
    #[error("this is not an item we can read; copy it in the game with Ctrl+C")]
    NotAnItem,
    #[error(transparent)]
    Pob(PobError),
    #[error(transparent)]
    Build(#[from] BuildError),
}

/// The build wearing item in slot, once PoB says the item fits there.
pub fn wear_item(
    worker: &PobWorker,
    xml: BuildXml,
    slot: &str,
    item: ItemText,
) -> Result<BuildXml, WearError> {
    let trial = worker.try_item(xml.clone(), item.clone()).recv();
    check_fit(trial.unwrap_or(Err(PobError::WorkerGone)), slot)?;
    Ok(with_item(xml, slot, &item)?)
}

/// PoB tries only the weapon set in use, so a swap weapon is checked as a main one.
fn check_fit(trial: Result<ItemTrial, PobError>, slot: &str) -> Result<(), WearError> {
    let trial = trial.map_err(|error| match error {
        PobError::UnreadableItem => WearError::NotAnItem,
        other => WearError::Pob(other),
    })?;
    let tried = slot.strip_suffix(" Swap").unwrap_or(slot);
    if trial.slots.iter().any(|fit| fit.slot == tried) {
        Ok(())
    } else {
        Err(WearError::WrongSlot(slot.to_owned()))
    }
}

#[cfg(test)]
#[path = "wear_tests.rs"]
mod tests;
