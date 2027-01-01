use super::*;

fn stats(attributes: Attributes) -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 1000.0,
        fire_res: 75.0,
        cold_res: 75.0,
        lightning_res: 75.0,
        chaos_res: 0.0,
        total_ehp: 5000.0,
        spirit: 0.0,
        spirit_unreserved: 0.0,
        energy_shield: 0.0,
        missing_fire_res: 0.0,
        missing_cold_res: 0.0,
        missing_lightning_res: 0.0,
        missing_chaos_res: 75.0,
        chaos_immune: false,
        uncapped_res: [0.0; 3],
        attributes,
    }
}

fn met() -> BuildStats {
    stats(Attributes {
        str: 20,
        dex: 20,
        int: 80,
        req_str: 10,
        req_dex: 10,
        req_int: 60,
    })
}

fn int(int: u32, req_int: u32) -> BuildStats {
    stats(Attributes {
        int,
        req_int,
        ..met().attributes
    })
}

fn str_(str: u32, req_str: u32) -> BuildStats {
    stats(Attributes {
        str,
        req_str,
        ..met().attributes
    })
}

#[test]
fn int_need_65_with_int_50_after_flags_int_needs_65_has_50() {
    assert_eq!(
        attribute_flags(&met(), &int(50, 65)),
        [AttributeFlag {
            attribute: Attribute::Int,
            needs: 65,
            has: 50
        }]
    );
}

#[test]
fn int_need_65_with_int_65_after_flags_nothing() {
    assert_eq!(attribute_flags(&met(), &int(65, 65)), []);
}

#[test]
fn str_already_10_short_before_and_10_short_after_flags_nothing() {
    assert_eq!(attribute_flags(&str_(20, 30), &str_(25, 35)), []);
}

#[test]
fn str_5_short_before_and_20_short_after_flags_str() {
    assert_eq!(
        attribute_flags(&str_(20, 25), &str_(20, 40)),
        [AttributeFlag {
            attribute: Attribute::Str,
            needs: 40,
            has: 20
        }]
    );
}

#[test]
fn dex_and_int_both_short_flags_dex_then_int() {
    let after = stats(Attributes {
        dex: 5,
        req_dex: 30,
        int: 10,
        req_int: 65,
        ..met().attributes
    });

    let flagged: Vec<Attribute> = attribute_flags(&met(), &after)
        .iter()
        .map(|flag| flag.attribute)
        .collect();

    assert_eq!(flagged, [Attribute::Dex, Attribute::Int]);
}
