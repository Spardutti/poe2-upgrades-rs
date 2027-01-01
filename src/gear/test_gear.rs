use crate::pob::{Attributes, BuildStats, GearSlot, SlotItem};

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

pub(crate) fn stats(total_ehp: f64) -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 591.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp,
        spirit: 0.0,
        spirit_unreserved: 0.0,
        energy_shield: 0.0,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        uncapped_res: [0.0; 3],
        attributes: Attributes::default(),
    }
}
