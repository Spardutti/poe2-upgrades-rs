use crate::pob::BaseChoice;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TradeError {
    #[error("could not reach the trade site: {0}")]
    Http(#[from] ureq::Error),
    #[error("the trade site answered {status}: {message}")]
    Status { status: u16, message: String },
    #[error("the trade site says the search is too complex")]
    TooComplex,
    #[error("the trade site asks us to wait {wait_secs} s")]
    RateLimited { wait_secs: u64 },
    #[error("the trade site sent a reply we do not understand: {0}")]
    BadReply(#[from] serde_json::Error),
    #[error("searching for a {0} is not supported yet")]
    UnknownItemType(String),
    #[error("none of the mods this search starts from are on the trade site")]
    NoSearchableMods,
    #[error("{base} needs level {needs} and you are level {level}, so no listing can fit")]
    BaseAboveLevel {
        base: String,
        needs: u8,
        level: u8,
        lower: Option<BaseChoice>,
    },
    #[error("no {0} listing matches this search; try Similar bases")]
    NoSameBaseListing(String),
    #[error("{0} is not a base of the same kind")]
    NotSameKind(String),
    #[error("a unique always keeps its own base")]
    UniqueKeepsBase,
    #[error("this listing is sold or no longer instant buyout")]
    NoHideout,
    #[error("item pictures only come from web.poecdn.com")]
    IconHost,
}
