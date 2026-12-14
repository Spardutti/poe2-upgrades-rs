use super::*;

const RING: &str =
    "Rarity: Rare\nGale Loop\nSapphire Ring\n--------\n+20% to Cold Resistance (implicit)";

#[test]
fn with_line_puts_plus_40_life_after_the_rings_fire_res_line() {
    let text = format!("{RING}\n--------\n+20% to Fire Resistance");

    assert_eq!(
        with_line(&text, "+40 to maximum Life"),
        format!("{text}\n+40 to maximum Life")
    );
}

#[test]
fn with_line_on_a_ring_with_no_explicits_adds_a_separator_then_the_life_line() {
    assert_eq!(
        with_line(RING, "+40 to maximum Life"),
        format!("{RING}\n--------\n+40 to maximum Life")
    );
}

#[test]
fn with_line_on_a_normal_ring_with_no_mods_adds_a_separator_then_the_life_line() {
    assert_eq!(
        with_line("Rarity: Normal\nSapphire Ring", "+40 to maximum Life"),
        "Rarity: Normal\nSapphire Ring\n--------\n+40 to maximum Life"
    );
}
