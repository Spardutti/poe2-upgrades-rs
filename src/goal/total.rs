use crate::pob::GearSlot;

/// The sum of every line that reads as template, like "#% increased Rarity of Items found".
pub fn line_total<'a>(_lines: impl IntoIterator<Item = &'a String>, _template: &str) -> f64 {
    unimplemented!("stub: add the number of each line whose template() matches")
}

/// What the gear you keep already adds: armour, jewellery and main weapons outside changed.
pub fn worn_total(_gear: &[GearSlot], _changed: &[String], _template: &str) -> f64 {
    unimplemented!(
        "stub: line_total over each kept item's enchants, runes, implicits and explicits"
    )
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "stub"]
    fn r1_rarity_16_on_the_base_and_27_on_a_mod_is_43() {}

    #[test]
    #[ignore = "stub"]
    fn r1_rarity_16_on_kept_boots_counts_and_12_on_changed_gloves_does_not() {}

    #[test]
    #[ignore = "stub"]
    fn r1_a_jewel_a_flask_and_a_swap_weapon_do_not_count() {}
}
