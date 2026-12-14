mod gap;
mod pairing;
#[cfg(test)]
mod test_gear;

pub use gap::{Gap, SlotGap, slot_gaps};
pub use pairing::{Placement, SlotPair, pair_gear};
