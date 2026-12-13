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

struct Resist {
    element: Element,
    before: f64,
    after: f64,
    missing_before: f64,
    missing_after: f64,
}

/// A capped resist that falls below cap, or an uncapped one that falls further; chaos is skipped under CI.
pub(crate) fn resist_flags(before: &BuildStats, after: &BuildStats) -> Vec<ResistFlag> {
    resists(before, after)
        .into_iter()
        .filter_map(|resist| {
            if resist.missing_before == 0.0 && resist.missing_after > 0.0 {
                Some(ResistFlag::DropsBelowCap(resist.element))
            } else if resist.missing_before > 0.0 && resist.after < resist.before {
                Some(ResistFlag::LowersUncapped(resist.element))
            } else {
                None
            }
        })
        .collect()
}

fn resists(before: &BuildStats, after: &BuildStats) -> Vec<Resist> {
    let resist = |element, before, after, missing_before, missing_after| Resist {
        element,
        before,
        after,
        missing_before,
        missing_after,
    };
    let mut all = vec![
        resist(
            Element::Fire,
            before.fire_res,
            after.fire_res,
            before.missing_fire_res,
            after.missing_fire_res,
        ),
        resist(
            Element::Cold,
            before.cold_res,
            after.cold_res,
            before.missing_cold_res,
            after.missing_cold_res,
        ),
        resist(
            Element::Lightning,
            before.lightning_res,
            after.lightning_res,
            before.missing_lightning_res,
            after.missing_lightning_res,
        ),
    ];
    if !before.chaos_immune {
        all.push(resist(
            Element::Chaos,
            before.chaos_res,
            after.chaos_res,
            before.missing_chaos_res,
            after.missing_chaos_res,
        ));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> BuildStats {
        BuildStats {
            combined_dps: 1000.0,
            life: 600.0,
            fire_res: 7.0,
            cold_res: 75.0,
            lightning_res: 75.0,
            chaos_res: 0.0,
            total_ehp: 5000.0,
            spirit_unreserved: 30.0,
            missing_fire_res: 68.0,
            missing_cold_res: 0.0,
            missing_lightning_res: 0.0,
            missing_chaos_res: 75.0,
            chaos_immune: false,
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
            ..stats()
        };
        let after = BuildStats {
            chaos_res: -20.0,
            missing_chaos_res: 95.0,
            chaos_immune: true,
            ..stats()
        };

        assert_eq!(resist_flags(&before, &after), []);
    }
}
