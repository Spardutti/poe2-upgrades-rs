use super::build_tag::{tag_attribute, tags};
use super::{BuildError, BuildXml};
use serde::Serialize;

/// One <ItemSet> of a build: a variant the user can pick, like "Endgame - CoA Comet".
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemSetChoice {
    pub id: String,
    pub title: String,
}

/// Every <ItemSet> in file order; a blank title reads "Item set <id>".
pub fn item_sets(xml: &BuildXml) -> Vec<ItemSetChoice> {
    tags(xml.as_str(), "ItemSet")
        .into_iter()
        .filter_map(|(_, tag)| {
            let id = tag_attribute(tag, "id")?.to_owned();
            let title = unescape(tag_attribute(tag, "title").unwrap_or("").trim());
            let title = if title.is_empty() {
                format!("Item set {id}")
            } else {
                title
            };
            Some(ItemSetChoice { id, title })
        })
        .collect()
}

/// The build with <Items activeItemSet> set to id; tree and skills stay as they are.
pub fn with_item_set(xml: BuildXml, id: &str) -> Result<BuildXml, BuildError> {
    let missing = || BuildError::NoItemSet(id.to_owned());
    if !item_sets(&xml).iter().any(|set| set.id == id) {
        return Err(missing());
    }
    let (at, tag) = *tags(xml.as_str(), "Items").first().ok_or_else(missing)?;
    let rewritten = match tag_attribute(tag, "activeItemSet") {
        Some(old) => tag.replacen(
            &format!("activeItemSet=\"{old}\""),
            &format!("activeItemSet=\"{id}\""),
            1,
        ),
        None => format!("<Items activeItemSet=\"{id}\"{}", &tag["<Items".len()..]),
    };
    let text = format!(
        "{}{rewritten}{}",
        &xml.text[..at],
        &xml.text[at + tag.len()..]
    );
    Ok(BuildXml { text, ..xml })
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_SETS: &str = r#"<PathOfBuilding2><Items activeItemSet="1" weaponSet="1"><ItemSet id="1" title="Act 1"/><ItemSet id="2" title="Endgame &amp; maps"/></Items></PathOfBuilding2>"#;

    fn choice(id: &str, title: &str) -> ItemSetChoice {
        ItemSetChoice {
            id: id.to_owned(),
            title: title.to_owned(),
        }
    }

    #[test]
    fn two_item_sets_act_1_and_endgame_come_back_in_file_order() {
        let sets = item_sets(&BuildXml::for_test(TWO_SETS));

        assert_eq!(sets, [choice("1", "Act 1"), choice("2", "Endgame & maps")]);
    }

    #[test]
    fn blank_title_on_item_set_3_reads_item_set_3() {
        let sets = item_sets(&BuildXml::for_test(r#"<ItemSet id="3" title=""/>"#));

        assert_eq!(sets, [choice("3", "Item set 3")]);
    }

    #[test]
    fn picking_set_2_rewrites_active_item_set_1_to_2() {
        let xml = with_item_set(BuildXml::for_test(TWO_SETS), "2").unwrap();

        assert_eq!(
            xml.as_str(),
            TWO_SETS.replace(r#"activeItemSet="1""#, r#"activeItemSet="2""#)
        );
    }

    #[test]
    fn items_tag_without_active_item_set_gets_one() {
        let text = r#"<Items weaponSet="1"><ItemSet id="2" title="B"/></Items>"#;

        let xml = with_item_set(BuildXml::for_test(text), "2").unwrap();

        assert_eq!(
            xml.as_str(),
            r#"<Items activeItemSet="2" weaponSet="1"><ItemSet id="2" title="B"/></Items>"#
        );
    }

    #[test]
    fn picking_set_9_that_does_not_exist_is_no_item_set() {
        let result = with_item_set(BuildXml::for_test(TWO_SETS), "9");

        assert!(matches!(result, Err(BuildError::NoItemSet(id)) if id == "9"));
    }
}
