/// PoB's item type to the trade site's category option, e.g. "Body Armour" -> "armour.chest".
pub(crate) fn trade_category(item_type: &str) -> Option<&'static str> {
    Some(match item_type {
        "Amulet" => "accessory.amulet",
        "Belt" => "accessory.belt",
        "Ring" => "accessory.ring",
        "Body Armour" => "armour.chest",
        "Boots" => "armour.boots",
        "Buckler" => "armour.buckler",
        "Focus" => "armour.focus",
        "Gloves" => "armour.gloves",
        "Helmet" => "armour.helmet",
        "Quiver" => "armour.quiver",
        "Shield" => "armour.shield",
        "Bow" => "weapon.bow",
        "Claw" => "weapon.claw",
        "Crossbow" => "weapon.crossbow",
        "Dagger" => "weapon.dagger",
        "Flail" => "weapon.flail",
        "One Hand Axe" => "weapon.oneaxe",
        "One Hand Mace" => "weapon.onemace",
        "One Hand Sword" => "weapon.onesword",
        "Quarterstaff" => "weapon.warstaff",
        "Sceptre" => "weapon.sceptre",
        "Spear" => "weapon.spear",
        "Staff" => "weapon.staff",
        "Talisman" => "weapon.talisman",
        "Two Hand Axe" => "weapon.twoaxe",
        "Two Hand Mace" => "weapon.twomace",
        "Two Hand Sword" => "weapon.twosword",
        "Wand" => "weapon.wand",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_is_accessory_ring() {
        assert_eq!(trade_category("Ring"), Some("accessory.ring"));
    }

    #[test]
    fn body_armour_is_armour_chest() {
        assert_eq!(trade_category("Body Armour"), Some("armour.chest"));
    }

    #[test]
    fn quarterstaff_is_weapon_warstaff() {
        assert_eq!(trade_category("Quarterstaff"), Some("weapon.warstaff"));
    }

    #[test]
    fn two_hand_mace_is_weapon_twomace() {
        assert_eq!(trade_category("Two Hand Mace"), Some("weapon.twomace"));
    }

    #[test]
    fn flask_is_none() {
        assert_eq!(trade_category("Flask"), None);
    }
}
