use super::SlotItem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GearSlot {
    pub slot: String,
    pub item: Option<SlotItem>,
    pub locked: bool,
}
