use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PobError {
    #[error("{0} is missing; run scripts/setup-pob.sh")]
    Missing(PathBuf),
    #[error("could not start LuaJIT: {0}")]
    Spawn(std::io::Error),
    #[error("talking to PoB failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("PoB did not answer {what} within {after:?}")]
    Timeout { what: &'static str, after: Duration },
    #[error("PoB exited")]
    Exited,
    #[error("PoB sent a reply we do not understand: {0}")]
    BadReply(#[from] serde_json::Error),
    #[error("PoB could not calculate the build: {0}")]
    Pob(String),
    #[error("PoB does not know this item's base yet")]
    UnreadableItem,
    #[error("the PoB worker thread stopped")]
    WorkerGone,
}
