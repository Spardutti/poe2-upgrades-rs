use crate::pob::{GearSlot, Rarity, SlotItem};

pub(crate) fn item(name: &str) -> SlotItem {
    SlotItem {
        rarity: Rarity::Rare,
        name: name.to_owned(),
        base: "Topaz Ring".to_owned(),
        base_level: 1,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        implicits: Vec::new(),
        explicits: vec!["+50 to maximum Life".to_owned()],
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

pub(crate) fn slot(name: &str, item_name: Option<&str>) -> GearSlot {
    GearSlot {
        slot: name.to_owned(),
        item: item_name.map(item),
        locked: false,
    }
}
