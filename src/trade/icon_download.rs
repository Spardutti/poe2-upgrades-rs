use super::icon::check_icon_url;
use super::{TradeClient, TradeError};
use std::io::Read;

const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;

impl TradeClient {
    pub fn icon_bytes(&self, url: &str) -> Result<Vec<u8>, TradeError> {
        check_icon_url(url)?;
        let mut reply = self.agent.get(url).call()?;
        let status = reply.status().as_u16();
        if status != 200 {
            return Err(TradeError::Status {
                status,
                message: "the item picture did not download".to_owned(),
            });
        }
        let mut bytes = Vec::new();
        reply
            .body_mut()
            .as_reader()
            .take(MAX_ICON_BYTES)
            .read_to_end(&mut bytes)
            .map_err(|error| TradeError::Http(error.into()))?;
        Ok(bytes)
    }
}
