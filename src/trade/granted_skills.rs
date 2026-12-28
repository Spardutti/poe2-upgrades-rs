use crate::pob::SlotItem;

pub fn drop_granted_skills(item: &mut SlotItem) {
    let keeps = |line: &String| !line.starts_with("Grants Skill: ");
    item.implicits.retain(keeps);
    item.explicits.retain(keeps);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropping_heart_of_ice_leaves_the_spirit_line_and_the_arcane_surge_implicit() {
        let own = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
        let mut robe = SlotItem {
            implicits: own(&[
                "31% increased effect of Arcane Surge on you",
                "Grants Skill: Level 18 Heart of Ice",
            ]),
            explicits: own(&["+61 to Spirit", "Grants Skill: Heart of Ice"]),
            ..SlotItem::for_test("Soul Salvation")
        };

        drop_granted_skills(&mut robe);

        assert_eq!(
            [robe.implicits, robe.explicits].concat(),
            [
                "31% increased effect of Arcane Surge on you",
                "+61 to Spirit"
            ]
        );
    }
}
