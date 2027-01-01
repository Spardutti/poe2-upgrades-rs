use super::Listing;
use crate::pob::SlotItem;

impl Listing {
    pub(crate) fn counted_runes(&self) -> &Vec<String> {
        self.your_runes.as_ref().unwrap_or(&self.runes)
    }
}

/// Its rune lines show raised values another item would not give.
fn raises_its_runes(item: &SlotItem) -> bool {
    item.explicits
        .iter()
        .any(|line| line.ends_with("increased effect of Socketed Augment Items"))
}

/// The site and PoB wrap Bonded lines differently, and each has its own order.
fn main_lines(runes: &[String]) -> Vec<&String> {
    let mut lines: Vec<&String> = runes
        .iter()
        .filter(|line| !line.starts_with("Bonded: "))
        .collect();
    lines.sort();
    lines
}

/// "Can roll Marksman modifiers": the mods it opened may not outlive a rune swap.
fn unlocks_mods(runes: &[String]) -> bool {
    runes
        .iter()
        .any(|line| line.starts_with("Can roll ") && line.ends_with(" modifiers"))
}

pub fn worn_with_runes<'a>(
    worn: Option<&'a SlotItem>,
    searched_type: &str,
) -> Option<&'a SlotItem> {
    worn.filter(|item| {
        !item.runes.is_empty()
            && item.item_type == searched_type
            && !raises_its_runes(item)
            && !unlocks_mods(&item.runes)
    })
}

pub fn count_your_runes(listings: &mut [Listing], worn: Option<&SlotItem>, searched_type: &str) {
    let Some(worn) = worn_with_runes(worn, searched_type) else {
        return;
    };
    for listing in listings {
        if listing.sockets >= worn.sockets
            && !unlocks_mods(&listing.runes)
            && main_lines(&listing.runes) != main_lines(&worn.runes)
        {
            listing.your_runes = Some(worn.runes.clone());
        }
    }
}

#[cfg(test)]
#[path = "your_runes_tests.rs"]
mod tests;
