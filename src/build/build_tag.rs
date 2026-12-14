/// The value of name="..." on the build's <Build> tag.
pub(crate) fn build_attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let start = text.match_indices("<Build").find_map(|(at, _)| {
        let after = text[at + "<Build".len()..].chars().next()?;
        after.is_whitespace().then_some(at)
    })?;
    let tag = &text[start..start + text[start..].find('>')?];
    let prefix = format!("{name}=\"");
    let rest = tag
        .split_whitespace()
        .find_map(|attribute| attribute.strip_prefix(prefix.as_str()))?;
    Some(&rest[..rest.find('"')?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_name_on_the_build_tag_is_sorceress() {
        let tag = r#"<Build ascendClassName="Stormweaver" className="Sorceress" level="62">"#;

        assert_eq!(build_attribute(tag, "className"), Some("Sorceress"));
    }

    #[test]
    fn class_name_does_not_match_inside_ascend_class_name() {
        let tag = r#"<Build ascendClassName="Stormweaver" level="62">"#;

        assert_eq!(build_attribute(tag, "className"), None);
    }

    #[test]
    fn a_buildings_tag_is_not_the_build_tag() {
        assert_eq!(
            build_attribute(r#"<Buildings className="X">"#, "className"),
            None
        );
    }
}
