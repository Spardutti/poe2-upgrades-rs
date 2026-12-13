use super::BuildXml;

/// The level="N" on the build's <Build> tag; None when missing or not 1-100.
pub fn character_level(xml: &BuildXml) -> Option<u8> {
    let text = xml.as_str();
    let start = text.match_indices("<Build").find_map(|(at, _)| {
        let after = text[at + "<Build".len()..].chars().next()?;
        after.is_whitespace().then_some(at)
    })?;
    let tag = &text[start..start + text[start..].find('>')?];
    let rest = tag
        .split_whitespace()
        .find_map(|attribute| attribute.strip_prefix("level=\""))?;
    let level: u8 = rest[..rest.find('"')?].parse().ok()?;
    (1..=100).contains(&level).then_some(level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::decode_export_code;

    fn level_of(xml: &str) -> Option<u8> {
        character_level(&BuildXml::for_test(xml))
    }

    #[test]
    fn build_tag_with_level_39_gives_39() {
        assert_eq!(
            level_of(
                r#"<PathOfBuilding2><Build className="Sorceress" level="39"/></PathOfBuilding2>"#
            ),
            Some(39)
        );
    }

    #[test]
    fn build_without_level_gives_none() {
        assert_eq!(
            level_of(r#"<PathOfBuilding2><Build className="Sorceress"/></PathOfBuilding2>"#),
            None
        );
    }

    #[test]
    fn level_on_another_tag_is_ignored() {
        assert_eq!(
            level_of(
                r#"<PathOfBuilding2><Build className="Sorceress"/><Gem level="20"/></PathOfBuilding2>"#
            ),
            None
        );
    }

    #[test]
    fn level_after_a_newline_and_tab_gives_39() {
        assert_eq!(level_of("<Build\n\tlevel=\"39\">"), Some(39));
    }

    #[test]
    fn level_100_gives_100() {
        assert_eq!(level_of(r#"<Build level="100">"#), Some(100));
    }

    #[test]
    fn level_0_gives_none() {
        assert_eq!(level_of(r#"<Build level="0">"#), None);
    }

    #[test]
    fn level_101_gives_none() {
        assert_eq!(level_of(r#"<Build level="101">"#), None);
    }

    #[test]
    fn fixture_build_txt_is_level_39() {
        let code = include_str!("../../tests/fixtures/build.txt");

        assert_eq!(
            character_level(&decode_export_code(code).unwrap()),
            Some(39)
        );
    }
}
