mod gap;
mod pairing;
#[cfg(test)]
pub(crate) mod test_gear;
mod wear;

pub use gap::{Gap, GapJob, SlotGap, slot_gaps};
pub use pairing::{Placement, SlotPair, pair_gear};
pub use wear::{WearError, wear_item};
