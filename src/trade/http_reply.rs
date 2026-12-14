use super::TradeError;
use super::reply::status_error;
use ureq::http::Response;

pub(crate) fn whisper_body(token: &str) -> String {
    serde_json::json!({ "token": token }).to_string()
}

pub(super) fn body_if_ok(mut reply: Response<ureq::Body>) -> Result<String, TradeError> {
    let status = reply.status().as_u16();
    let retry_after = reply
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = reply.body_mut().read_to_string()?;
    if (200..300).contains(&status) {
        Ok(body)
    } else {
        Err(status_error(status, retry_after.as_deref(), &body))
    }
}

/// Percent-encodes everything but letters, digits and -_.~, for a path or query part.
pub(super) fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
#[path = "http_reply_tests.rs"]
mod tests;
