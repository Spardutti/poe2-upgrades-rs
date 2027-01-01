use super::TradeError;
use super::site_wording::WORDINGS;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModKind {
    Implicit,
    Explicit,
    Skill,
}

/// The trade site's mod list, keyed by text template, for the implicit, explicit and skill groups.
/// A template can hold two ids, e.g. "# to Spirit" local to a sceptre and global elsewhere.
#[derive(Debug)]
pub struct StatIndex {
    implicit: HashMap<String, Vec<String>>,
    explicit: HashMap<String, Vec<String>>,
    skill: HashMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct StatsReply {
    result: Vec<Group>,
}

#[derive(Debug, Deserialize)]
struct Group {
    id: String,
    entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    text: String,
}

impl StatIndex {
    /// Reads the body of /api/trade2/data/stats.
    pub fn from_json(json: &str) -> Result<Self, TradeError> {
        let reply: StatsReply = serde_json::from_str(json)?;
        let mut index = Self {
            implicit: HashMap::new(),
            explicit: HashMap::new(),
            skill: HashMap::new(),
        };
        for group in reply.result {
            let map = match group.id.as_str() {
                "implicit" => &mut index.implicit,
                "explicit" => &mut index.explicit,
                "skill" => &mut index.skill,
                _ => continue,
            };
            for entry in group.entries {
                if let Some(wording) = WORDINGS.iter().find(|w| w.site == entry.text) {
                    let ours = map.entry(wording.ours.to_owned()).or_default();
                    ours.push(entry.id.clone());
                }
                map.entry(entry.text).or_default().push(entry.id);
            }
        }
        Ok(index)
    }

    /// "+30% to Fire Resistance" as Explicit -> ["explicit.stat_3372524247"].
    pub(crate) fn find(&self, kind: ModKind, line: &str) -> Option<&[String]> {
        let map = match kind {
            ModKind::Implicit => &self.implicit,
            ModKind::Explicit => &self.explicit,
            ModKind::Skill => &self.skill,
        };
        map.get(&template(line)).map(Vec::as_slice)
    }
}

/// Numbers become # and their sign goes: "+30% to Fire Resistance" -> "#% to Fire Resistance".
pub(crate) fn template(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let signed = (c == '+' || c == '-') && chars.peek().is_some_and(char::is_ascii_digit);
        if !(signed || c.is_ascii_digit()) {
            out.push(c);
            continue;
        }
        while chars.next_if(|n| n.is_ascii_digit() || *n == '.').is_some() {}
        out.push('#');
    }
    if out == "Inherent Rage loss starts # second later" {
        return "Inherent Rage loss starts # seconds later".to_owned();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATS: &str = r##"{"result":[
        {"id":"pseudo","label":"Pseudo","entries":[{"id":"pseudo.fire","text":"#% to Fire Resistance","type":"pseudo"}]},
        {"id":"explicit","label":"Explicit","entries":[{"id":"explicit.stat_3372524247","text":"#% to Fire Resistance","type":"explicit"}]},
        {"id":"implicit","label":"Implicit","entries":[{"id":"implicit.stat_4220027924","text":"#% to Cold Resistance","type":"implicit"}]}
    ]}"##;

    #[test]
    fn template_of_plus_30_fire_res_is_hash_percent_to_fire_resistance() {
        assert_eq!(template("+30% to Fire Resistance"), "#% to Fire Resistance");
    }

    #[test]
    fn template_of_adds_5_to_10_fire_damage_has_two_hashes() {
        assert_eq!(
            template("Adds 5 to 10 Fire Damage to Attacks"),
            "Adds # to # Fire Damage to Attacks"
        );
    }

    #[test]
    fn template_of_decimal_1_5_life_regen_is_hash() {
        assert_eq!(
            template("Regenerate 1.5% of maximum Life per second"),
            "Regenerate #% of maximum Life per second"
        );
    }

    #[test]
    fn template_keeps_a_dash_that_is_not_a_sign() {
        assert_eq!(template("Non-Channelling Skills"), "Non-Channelling Skills");
    }

    #[test]
    fn finds_explicit_fire_res_id_3372524247() {
        let index = StatIndex::from_json(STATS).unwrap();

        assert_eq!(
            index.find(ModKind::Explicit, "+30% to Fire Resistance"),
            Some(&["explicit.stat_3372524247".to_owned()][..])
        );
    }

    #[test]
    fn implicit_line_is_not_found_in_the_explicit_group() {
        let index = StatIndex::from_json(STATS).unwrap();

        assert_eq!(
            index.find(ModKind::Implicit, "+30% to Fire Resistance"),
            None
        );
    }

    #[test]
    fn finds_implicit_cold_res_id_4220027924() {
        let index = StatIndex::from_json(STATS).unwrap();

        assert_eq!(
            index.find(ModKind::Implicit, "+20% to Cold Resistance"),
            Some(&["implicit.stat_4220027924".to_owned()][..])
        );
    }

    #[test]
    fn spirit_with_two_ids_keeps_both_in_the_site_order() {
        let json = r##"{"result":[{"id":"explicit","entries":[
            {"id":"explicit.stat_3981240776","text":"# to Spirit"},
            {"id":"explicit.stat_2704225257","text":"# to Spirit"}]}]}"##;

        let index = StatIndex::from_json(json).unwrap();

        assert_eq!(
            index.find(ModKind::Explicit, "+30 to Spirit").unwrap(),
            ["explicit.stat_3981240776", "explicit.stat_2704225257"]
        );
    }

    #[test]
    fn json_without_result_is_bad_reply() {
        assert!(matches!(
            StatIndex::from_json("{}"),
            Err(TradeError::BadReply(_))
        ));
    }
}
