use crate::pob::{Attributes, BuildStats};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Attribute {
    Str,
    Dex,
    Int,
}

/// After the swap something worn asks for `needs` of attribute, and the character has only `has`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AttributeFlag {
    pub attribute: Attribute,
    pub needs: u32,
    pub has: u32,
}

/// Attributes the swap leaves short, or shorter than before; a shortfall the build already had is not blamed on the item.
pub fn attribute_flags(before: &BuildStats, after: &BuildStats) -> Vec<AttributeFlag> {
    [Attribute::Str, Attribute::Dex, Attribute::Int]
        .into_iter()
        .filter_map(|attribute| {
            let (needs, has) = need_and_have(&after.attributes, attribute);
            let gap_before = gap(need_and_have(&before.attributes, attribute));
            (gap((needs, has)) > gap_before).then_some(AttributeFlag {
                attribute,
                needs,
                has,
            })
        })
        .collect()
}

fn need_and_have(attributes: &Attributes, attribute: Attribute) -> (u32, u32) {
    match attribute {
        Attribute::Str => (attributes.req_str, attributes.str),
        Attribute::Dex => (attributes.req_dex, attributes.dex),
        Attribute::Int => (attributes.req_int, attributes.int),
    }
}

fn gap((needs, has): (u32, u32)) -> u32 {
    needs.saturating_sub(has)
}

#[cfg(test)]
#[path = "attributes_tests.rs"]
mod tests;
