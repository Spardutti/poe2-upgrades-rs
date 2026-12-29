use super::Listing;
use crate::pob::SlotItem;

impl Listing {
    pub(crate) fn counted_runes(&self) -> &Vec<String> {
        self.your_runes.as_ref().unwrap_or(&self.runes)
    }
}

pub fn worn_with_runes<'a>(
    worn: Option<&'a SlotItem>,
    searched_type: &str,
) -> Option<&'a SlotItem> {
    worn.filter(|item| !item.runes.is_empty() && item.item_type == searched_type)
}

pub fn count_your_runes(listings: &mut [Listing], worn: Option<&SlotItem>, searched_type: &str) {
    let Some(worn) = worn_with_runes(worn, searched_type) else {
        return;
    };
    for listing in listings {
        if listing.sockets >= worn.sockets && listing.runes != worn.runes {
            listing.your_runes = Some(worn.runes.clone());
        }
    }
}

#[cfg(test)]
#[path = "your_runes_tests.rs"]
mod tests;
