use crate::pob::BuildStats;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Element {
    Fire,
    Cold,
    Lightning,
    Chaos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ResistFlag {
    LowersUncapped(Element),
    DropsBelowCap(Element),
}

const ELEMENTS: [Element; 4] = [
    Element::Fire,
    Element::Cold,
    Element::Lightning,
    Element::Chaos,
];

/// A capped resist that falls below cap, or an uncapped one that falls further; chaos is skipped under CI.
pub(crate) fn resist_flags(before: &BuildStats, after: &BuildStats) -> Vec<ResistFlag> {
    ELEMENTS
        .into_iter()
        .filter(|element| *element != Element::Chaos || !after.chaos_immune)
        .filter_map(|element| flag(element, resist(before, element), resist(after, element)))
        .collect()
}

/// The resist, then how far it sits below its cap.
fn resist(stats: &BuildStats, element: Element) -> (f64, f64) {
    match element {
        Element::Fire => (stats.fire_res, stats.missing_fire_res),
        Element::Cold => (stats.cold_res, stats.missing_cold_res),
        Element::Lightning => (stats.lightning_res, stats.missing_lightning_res),
        Element::Chaos => (stats.chaos_res, stats.missing_chaos_res),
    }
}

fn flag(element: Element, before: (f64, f64), after: (f64, f64)) -> Option<ResistFlag> {
    let ((res_before, missing_before), (res_after, missing_after)) = (before, after);
    if missing_before == 0.0 && missing_after > 0.0 {
        Some(ResistFlag::DropsBelowCap(element))
    } else if missing_before > 0.0 && res_after < res_before {
        Some(ResistFlag::LowersUncapped(element))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            attributes: crate::pob::Attributes::default(),
        }
    }

    #[test]
    fn uncapped_fire_7_to_0_is_flagged_lowers_uncapped_fire() {
        let after = BuildStats {
            fire_res: 0.0,
            missing_fire_res: 75.0,
            ..stats()
        };

        assert_eq!(
            resist_flags(&stats(), &after),
            [ResistFlag::LowersUncapped(Element::Fire)]
        );
    }

    #[test]
    fn capped_cold_missing_0_to_missing_5_is_flagged_drops_below_cap_cold() {
        let after = BuildStats {
            cold_res: 70.0,
            missing_cold_res: 5.0,
            ..stats()
        };

        assert_eq!(
            resist_flags(&stats(), &after),
            [ResistFlag::DropsBelowCap(Element::Cold)]
        );
    }

    #[test]
    fn capped_lightning_staying_capped_has_no_flag() {
        let after = BuildStats {
            lightning_res: 75.0,
            missing_lightning_res: 0.0,
            ..stats()
        };

        assert_eq!(resist_flags(&stats(), &after), []);
    }

    #[test]
    fn uncapped_fire_7_to_20_has_no_flag() {
        let after = BuildStats {
            fire_res: 20.0,
            missing_fire_res: 55.0,
            ..stats()
        };

        assert_eq!(resist_flags(&stats(), &after), []);
    }

    #[test]
    fn chaos_0_to_minus_20_without_ci_is_flagged_lowers_uncapped_chaos() {
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            ..stats()
        };

        assert_eq!(
            resist_flags(&stats(), &after),
            [ResistFlag::LowersUncapped(Element::Chaos)]
        );
    }

    #[test]
    fn chaos_0_to_minus_20_with_ci_has_no_flag() {
        let before = BuildStats {
            chaos_immune: true,
            uncapped_res: [0.0; 3],
            ..stats()
        };
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            chaos_immune: true,
            uncapped_res: [0.0; 3],
            ..stats()
        };

        assert_eq!(resist_flags(&before, &after), []);
    }

    #[test]
    fn losing_ci_with_chaos_0_to_minus_20_is_flagged_lowers_uncapped_chaos() {
        let before = BuildStats {
            chaos_immune: true,
            uncapped_res: [0.0; 3],
            ..stats()
        };
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            ..stats()
        };

        assert_eq!(
            resist_flags(&before, &after),
            [ResistFlag::LowersUncapped(Element::Chaos)]
        );
    }
}
