use crate::pob::{GearSlot, SlotItem};

pub(crate) fn item(name: &str) -> SlotItem {
    SlotItem {
        explicits: vec!["+50 to maximum Life".to_owned()],
        ..SlotItem::for_test(name)
    }
}

pub(crate) fn slot(name: &str, item_name: Option<&str>) -> GearSlot {
    GearSlot {
        slot: name.to_owned(),
        item: item_name.map(item),
        locked: false,
    }
}
