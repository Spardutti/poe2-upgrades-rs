use super::stat_index::template;

/// A mod the trade site words its own way; ours times factor is the value the site stores.
#[derive(Debug)]
pub(super) struct SiteWording {
    pub ours: &'static str,
    pub site: &'static str,
    pub factor: f64,
}

pub(super) const WORDINGS: [SiteWording; 5] = [
    SiteWording {
        ours: "# metres to Dodge Roll distance",
        site: "# metre to Dodge Roll distance",
        factor: 1.0,
    },
    SiteWording {
        ours: "Inherent Rage loss starts # seconds later",
        site: "Inherent Rage loss starts 1 second later",
        factor: 1000.0,
    },
    SiteWording {
        ours: "#% reduced duration of Ailments on you",
        site: "#% increased duration of Ailments on you",
        factor: -1.0,
    },
    SiteWording {
        ours: "#% reduced Slowing Potency of Debuffs on You",
        site: "#% increased Slowing Potency of Debuffs on You",
        factor: -1.0,
    },
    SiteWording {
        ours: "Leech Life #% slower",
        site: "Leech Life #% faster",
        factor: -1.0,
    },
];

/// 1 for a line or template the site words and stores as the game does.
pub(super) fn site_factor(line: &str) -> f64 {
    let shape = template(line);
    WORDINGS
        .iter()
        .find(|wording| wording.ours == shape)
        .map_or(1.0, |wording| wording.factor)
}

#[cfg(test)]
#[path = "site_wording_tests.rs"]
mod tests;
