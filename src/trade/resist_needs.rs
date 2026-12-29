use crate::pob::{BuildStats, SlotItem};
use serde_json::{Value, json};

/// Per element you have capped, the percent a listing must carry to keep it so; None when it is not capped.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ResistNeeds {
    fire: Option<f64>,
    cold: Option<f64>,
    lightning: Option<f64>,
}

/// Compares your build with the same build wearing nothing in the slot.
pub fn resist_needs(yours: &BuildStats, emptied: &BuildStats) -> ResistNeeds {
    let need = |missing: f64, emptied: f64| (missing == 0.0).then_some(emptied);
    ResistNeeds {
        fire: need(yours.missing_fire_res, emptied.missing_fire_res),
        cold: need(yours.missing_cold_res, emptied.missing_cold_res),
        lightning: need(yours.missing_lightning_res, emptied.missing_lightning_res),
    }
}

impl ResistNeeds {
    /// Templates of the capped resists: past the need, more of them is worth nothing.
    pub(super) fn settled(&self) -> Vec<String> {
        let capped: Vec<&str> = self
            .elements()
            .into_iter()
            .filter(|(_, _, need)| need.is_some())
            .map(|(name, _, _)| name)
            .collect();
        let mut settled: Vec<String> = capped
            .iter()
            .map(|name| format!("#% to {name} Resistance"))
            .collect();
        for (at, first) in capped.iter().enumerate() {
            let pairs = capped[at + 1..].iter();
            settled.extend(pairs.map(|second| format!("#% to {first} and {second} Resistances")));
        }
        if capped.len() == self.elements().len() {
            settled.push("#% to all Elemental Resistances".to_owned());
        }
        settled
    }

    /// One group of the needed totals; the site adds up explicit, implicit, rune and all-resistance lines.
    pub(super) fn group(&self) -> Option<Value> {
        let filters: Vec<Value> = self
            .elements()
            .into_iter()
            .filter_map(|(_, id, need)| Some((id, need.filter(|need| *need > 0.0)?)))
            .map(|(id, need)| json!({ "id": id, "value": { "min": need } }))
            .collect();
        (!filters.is_empty()).then(|| json!({ "type": "and", "filters": filters }))
    }

    /// Your runes go into the listing too, so it only has to bring the rest.
    pub fn beyond_your_runes(self, worn: &SlotItem) -> Self {
        let rest = |name: &str, need: Option<f64>| {
            need.map(|need| (need - rune_resist(&worn.runes, name)).max(0.0))
        };
        Self {
            fire: rest("Fire", self.fire),
            cold: rest("Cold", self.cold),
            lightning: rest("Lightning", self.lightning),
        }
    }

    #[cfg(test)]
    pub(super) const fn for_test(
        fire: Option<f64>,
        cold: Option<f64>,
        lightning: Option<f64>,
    ) -> Self {
        Self {
            fire,
            cold,
            lightning,
        }
    }

    fn elements(&self) -> [(&'static str, &'static str, Option<f64>); 3] {
        [
            ("Fire", "pseudo.pseudo_total_fire_resistance", self.fire),
            ("Cold", "pseudo.pseudo_total_cold_resistance", self.cold),
            (
                "Lightning",
                "pseudo.pseudo_total_lightning_resistance",
                self.lightning,
            ),
        ]
    }
}

fn rune_resist(runes: &[String], element: &str) -> f64 {
    let own = format!("% to {element} Resistance");
    runes
        .iter()
        .filter_map(|line| {
            line.strip_suffix(&own)
                .or_else(|| line.strip_suffix("% to all Elemental Resistances"))?
                .parse::<f64>()
                .ok()
        })
        .sum()
}

#[cfg(test)]
#[path = "resist_needs_tests.rs"]
mod tests;
