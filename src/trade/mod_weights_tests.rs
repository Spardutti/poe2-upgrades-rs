use super::*;
use crate::pob::Attributes;

fn stats() -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 600.0,
        fire_res: 7.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp: 5000.0,
        spirit: 0.0,
        spirit_unreserved: 30.0,
        energy_shield: 0.0,
        missing_fire_res: 68.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        uncapped_res: [0.0; 3],
        attributes: Attributes::default(),
    }
}

fn ring() -> SlotItem {
    SlotItem {
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 0,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
        implicits: vec!["+20% to Cold Resistance".to_owned()],
        explicits: vec![
            "+40 to maximum Life".to_owned(),
            "+20% to Fire Resistance".to_owned(),
        ],
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

#[test]
fn losing_10_pct_dps_from_a_40_life_line_weighs_0_25_per_point() {
    let without = BuildStats {
        combined_dps: 1000.0 / 1.1,
        ..stats()
    };

    let worth = worth_per_point(&stats(), &without, Some(40.0));

    assert!((worth - 0.25).abs() < 1e-9, "got {worth}");
}

#[test]
fn a_20_fire_res_line_weighs_only_the_ehp_it_adds() {
    let without = BuildStats {
        missing_fire_res: 72.0,
        total_ehp: 4000.0,
        ..stats()
    };

    assert_eq!(worth_per_point(&stats(), &without, Some(20.0)), 1.25);
}

#[test]
fn a_line_that_raises_dps_when_removed_weighs_0() {
    let without = BuildStats {
        combined_dps: 1200.0,
        ..stats()
    };

    assert_eq!(worth_per_point(&stats(), &without, Some(40.0)), 0.0);
}

#[test]
fn a_line_with_no_number_weighs_its_whole_loss() {
    let without = BuildStats {
        total_ehp: 4500.0,
        ..stats()
    };

    let worth = worth_per_point(&stats(), &without, None);

    assert!((worth - 100.0 * 500.0 / 4500.0).abs() < 1e-9, "got {worth}");
}

#[test]
fn rare_ring_text_reads_rarity_name_base_then_mods() {
    assert_eq!(
        slot_item_text(&ring()),
        "Rarity: Rare\nGale Loop\nSapphire Ring\n--------\n+20% to Cold Resistance (implicit)\n--------\n+40 to maximum Life\n+20% to Fire Resistance"
    );
}

#[test]
fn without_life_line_drops_plus_40_life_and_keeps_fire_res() {
    let text = without_line(&slot_item_text(&ring()), "+40 to maximum Life");

    assert!(
        text.ends_with("--------\n+20% to Fire Resistance"),
        "got {text}"
    );
}

#[test]
fn without_implicit_line_drops_its_implicit_marked_form() {
    let text = without_line(&slot_item_text(&ring()), "+20% to Cold Resistance");

    assert_eq!(
        text,
        "Rarity: Rare\nGale Loop\nSapphire Ring\n--------\n+40 to maximum Life\n+20% to Fire Resistance"
    );
}

#[test]
fn without_the_last_explicits_drops_the_trailing_separator() {
    let text = without_line(
        "Rarity: Rare\nGale Loop\nSapphire Ring\n--------\n+20% to Cold Resistance (implicit)\n--------\n+40 to maximum Life",
        "+40 to maximum Life",
    );

    assert_eq!(
        text,
        "Rarity: Rare\nGale Loop\nSapphire Ring\n--------\n+20% to Cold Resistance (implicit)"
    );
}

#[test]
fn unweighed_line_has_no_per_point_worth() {
    let weights = ModWeights(HashMap::from([("+40 to maximum Life".to_owned(), 0.25)]));

    assert_eq!(
        (
            weights.per_point("+40 to maximum Life"),
            weights.per_point("+20% to Fire Resistance")
        ),
        (Some(0.25), None)
    );
}

#[test]
fn without_a_line_both_implicit_and_explicit_drops_only_the_implicit() {
    let text = "Rarity: Rare\nGale Loop\nRuby Ring\n--------\n+10% to Fire Resistance (implicit)\n--------\n+10% to Fire Resistance";

    assert_eq!(
        without_line(text, "+10% to Fire Resistance"),
        "Rarity: Rare\nGale Loop\nRuby Ring\n--------\n+10% to Fire Resistance"
    );
}

#[test]
fn magic_target_swapped_to_another_base_names_the_new_base() {
    let magic = SlotItem {
        rarity: Rarity::Magic,
        name: "Azure Amulet of the Cloud".to_owned(),
        base: "Gold Amulet".to_owned(),
        implicits: Vec::new(),
        explicits: Vec::new(),
        ..ring()
    };

    assert_eq!(slot_item_text(&magic), "Rarity: Magic\nGold Amulet");
}

#[path = "with_rollable_tests.rs"]
mod with_rollable;

#[path = "slot_fit_tests.rs"]
mod slot_fit_tests;
