pub(super) fn plain_text(description: &str) -> String {
    let mut out = String::with_capacity(description.len());
    let mut rest = description;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|at| open + at) else {
            break;
        };
        out.push_str(&rest[..open]);
        let tag = &rest[open + 1..close];
        out.push_str(tag.rsplit_once('|').map_or(tag, |(_, shown)| shown));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_with_a_bar_keeps_the_shown_text() {
        assert_eq!(
            plain_text("+22% to [Resistances|Lightning Resistance]"),
            "+22% to Lightning Resistance"
        );
    }

    #[test]
    fn markup_without_a_bar_keeps_the_word() {
        assert_eq!(
            plain_text("28% increased [Lightning] Damage"),
            "28% increased Lightning Damage"
        );
    }

    #[test]
    fn an_unclosed_bracket_stays_as_it_is() {
        assert_eq!(plain_text("a [b"), "a [b");
    }
}
