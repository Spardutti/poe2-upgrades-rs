use super::{TradeApi, TradeError};

/// Fetches listing_id again for a fresh token (it lasts ~5 min), then asks the site to travel there.
pub fn visit_hideout(
    api: &impl TradeApi,
    listing_id: &str,
    query_id: &str,
) -> Result<(), TradeError> {
    let token = api
        .fetch(&[listing_id.to_owned()], query_id)?
        .into_iter()
        .find(|listing| listing.id == listing_id)
        .and_then(|listing| listing.hideout_token)
        .ok_or(TradeError::NoHideout)?;
    api.whisper(&token)
}

#[cfg(test)]
#[path = "hideout_tests.rs"]
mod tests;
