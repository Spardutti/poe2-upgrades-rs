use super::*;

fn stats() -> BuildStats {
    BuildStats {
        mana: 0.0,
        evasion: 0.0,
        armour: 0.0,
        movement_speed_mod: 1.0,
        combined_dps: 1000.0,
        life: 600.0,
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
        attributes: crate::pob::Attributes::default(),
    }
}

fn with(dps: f64, ehp: f64) -> BuildStats {
    BuildStats {
        combined_dps: dps,
        total_ehp: ehp,
        ..stats()
    }
}

fn hidden(reason: HideReason) -> Verdict {
    Verdict::Hidden { reason }
}

fn shown(dps_pct: f64, ehp_pct: f64) -> Verdict {
    Verdict::Shown {
        gain: Gain {
            dps_pct,
            ehp_pct,
            res_points: 0.0,
        },
        flags: vec![],
    }
}

#[test]
fn spirit_unreserved_0_to_minus_1_is_hidden_as_spirit_short() {
    let after = BuildStats {
        combined_dps: 2000.0,
        spirit_unreserved: -1.0,
        energy_shield: 0.0,
        ..stats()
    };

    assert_eq!(judge(&stats(), &after), hidden(HideReason::SpiritShort));
}

#[test]
fn spirit_already_minus_5_staying_minus_5_is_not_hidden_for_spirit() {
    let before = BuildStats {
        spirit_unreserved: -5.0,
        energy_shield: 0.0,
        ..stats()
    };
    let after = BuildStats {
        combined_dps: 1100.0,
        ..before
    };

    assert_eq!(judge(&before, &after), shown(10.0, 0.0));
}

#[test]
fn no_change_in_dps_or_ehp_is_hidden_as_not_better() {
    assert_eq!(judge(&stats(), &stats()), hidden(HideReason::NotBetter));
}

#[test]
fn dps_plus_6_with_ehp_minus_5_is_shown() {
    assert_eq!(judge(&stats(), &with(1060.0, 4750.0)), shown(6.0, -5.0));
}

#[test]
fn dps_plus_5_with_ehp_minus_5_is_hidden_as_ehp_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(1050.0, 4750.0)),
        hidden(HideReason::EhpLossTooBig)
    );
}

#[test]
fn ehp_plus_2_with_dps_minus_1_is_shown() {
    assert_eq!(judge(&stats(), &with(990.0, 5100.0)), shown(-1.0, 2.0));
}

#[test]
fn ehp_plus_1_with_dps_minus_1_is_hidden_as_dps_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(990.0, 5050.0)),
        hidden(HideReason::DpsLossTooBig)
    );
}

#[test]
fn dps_minus_1_with_ehp_minus_1_tie_is_hidden_as_ehp_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(990.0, 4950.0)),
        hidden(HideReason::EhpLossTooBig)
    );
}

#[test]
fn fire_dropping_below_cap_is_flagged_on_a_shown_item() {
    let after = BuildStats {
        combined_dps: 1100.0,
        fire_res: 70.0,
        missing_fire_res: 5.0,
        ..stats()
    };

    let Verdict::Shown { flags, .. } = judge(&stats(), &after) else {
        panic!("expected Shown");
    };
    assert_eq!(
        flags,
        [ResistFlag::DropsBelowCap(crate::upgrade::Element::Fire)]
    );
}

#[test]
fn dps_minus_10_with_ehp_minus_1_is_hidden_as_dps_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(900.0, 4950.0)),
        hidden(HideReason::DpsLossTooBig)
    );
}

#[test]
fn dps_minus_1_with_ehp_minus_10_is_hidden_as_ehp_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(990.0, 4500.0)),
        hidden(HideReason::EhpLossTooBig)
    );
}

#[test]
fn dps_minus_2_with_ehp_minus_1_is_hidden_as_dps_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(980.0, 4950.0)),
        hidden(HideReason::DpsLossTooBig)
    );
}

#[test]
fn dps_flat_with_ehp_minus_1_is_hidden_as_ehp_loss_too_big() {
    assert_eq!(
        judge(&stats(), &with(1000.0, 4950.0)),
        hidden(HideReason::EhpLossTooBig)
    );
}
