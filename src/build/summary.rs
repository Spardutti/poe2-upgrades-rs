use super::BuildXml;
use super::build_tag::build_attribute;
use super::level::character_level;
use serde::Serialize;

/// What the saved-code labels show: "Stormweaver Sorceress, level 62".
#[derive(Debug, PartialEq, Serialize)]
pub struct BuildSummary {
    pub class: String,
    pub ascendancy: Option<String>,
    pub level: Option<u8>,
}

/// None when the <Build> tag has no class; PoB writes ascendClassName="None" before an ascendancy.
pub fn build_summary(xml: &BuildXml) -> Option<BuildSummary> {
    let text = xml.as_str();
    let ascendancy = build_attribute(text, "ascendClassName").filter(|name| *name != "None");
    Some(BuildSummary {
        class: build_attribute(text, "className")?.to_owned(),
        ascendancy: ascendancy.map(str::to_owned),
        level: character_level(xml),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary_of(tag: &str) -> Option<BuildSummary> {
        build_summary(&BuildXml::for_test(tag))
    }

    #[test]
    fn stormweaver_sorceress_level_62() {
        let tag = r#"<Build ascendClassName="Stormweaver" className="Sorceress" level="62">"#;

        let expected = BuildSummary {
            class: "Sorceress".to_owned(),
            ascendancy: Some("Stormweaver".to_owned()),
            level: Some(62),
        };
        assert_eq!(summary_of(tag), Some(expected));
    }

    #[test]
    fn ascendancy_none_is_no_ascendancy() {
        let tag = r#"<Build ascendClassName="None" className="Warrior" level="5">"#;

        assert_eq!(summary_of(tag).and_then(|s| s.ascendancy), None);
    }

    #[test]
    fn a_build_tag_without_a_class_has_no_summary() {
        assert_eq!(summary_of(r#"<Build level="5">"#), None);
    }
}
