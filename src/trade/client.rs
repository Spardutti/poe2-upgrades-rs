use super::listing::parse_fetch;
use super::pacing::Pacer;
use super::reply::{parse_leagues, parse_search, status_error};
use super::{League, Listing, Rates, SearchIds, Session, TradeError};
use std::sync::Arc;
use std::time::Duration;
use ureq::http::Response;

const SITE: &str = "https://www.pathofexile.com";
const NINJA: &str = "https://poe.ninja";
const USER_AGENT: &str = "poe2-upgrades/0.1";
const TIMEOUT: Duration = Duration::from_secs(15);

/// The trade-site calls; a test double stands in for the site.
pub trait TradeApi {
    fn search(&self, league: &str, body: &serde_json::Value) -> Result<SearchIds, TradeError>;
    fn fetch(&self, ids: &[String], query_id: &str) -> Result<Vec<Listing>, TradeError>;
    fn whisper(&self, token: &str) -> Result<(), TradeError>;
}

#[derive(Debug, Clone)]
pub struct TradeClient {
    pub(super) agent: ureq::Agent,
    session: Option<Session>,
    search_pacer: Arc<Pacer>,
    fetch_pacer: Arc<Pacer>,
    whisper_pacer: Arc<Pacer>,
}

impl TradeClient {
    /// A generic user agent, a 15 s timeout, and 4xx/5xx kept as replies for status_error.
    pub fn anonymous() -> Self {
        let agent = ureq::Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            agent,
            session: None,
            search_pacer: Arc::default(),
            fetch_pacer: Arc::default(),
            whisper_pacer: Arc::default(),
        }
    }

    /// Same agent and pacing; the session goes in a Cookie header on each call.
    pub fn with_session(&self, session: Option<Session>) -> Self {
        Self {
            session,
            ..self.clone()
        }
    }

    /// The body of /api/trade2/data/stats, for StatIndex::from_json.
    pub fn stats_json(&self) -> Result<String, TradeError> {
        self.get_ok("/api/trade2/data/stats")
    }

    pub fn leagues(&self) -> Result<Vec<League>, TradeError> {
        parse_leagues(&self.get_ok("/api/trade2/data/leagues")?)
    }

    /// poe.ninja's currency rates for league; a failure means prices stay unconverted.
    pub fn ninja_rates(&self, league: &str) -> Result<Rates, TradeError> {
        let url = format!(
            "{NINJA}/poe2/api/economy/exchange/current/overview?league={}&type=Currency",
            encode(league)
        );
        Rates::from_ninja_json(&body_if_ok(self.agent.get(url).call()?)?)
    }

    /// /my-account answers 200 when logged in and redirects to the login page when not.
    pub fn logged_in(&self) -> Result<bool, TradeError> {
        let Some(session) = &self.session else {
            return Ok(false);
        };
        let reply = self
            .agent
            .get(format!("{SITE}/my-account"))
            .header("Cookie", session.cookie_header())
            .config()
            .max_redirects(0)
            .build()
            .call()?;
        Ok(reply.status().as_u16() == 200)
    }

    pub(super) fn get_ok(&self, path: &str) -> Result<String, TradeError> {
        body_if_ok(self.get(path)?)
    }

    fn get(&self, path: &str) -> Result<Response<ureq::Body>, TradeError> {
        let mut request = self.agent.get(format!("{SITE}{path}"));
        if let Some(session) = &self.session {
            request = request.header("Cookie", session.cookie_header());
        }
        Ok(request.call()?)
    }
}

impl TradeApi for TradeClient {
    fn search(&self, league: &str, body: &serde_json::Value) -> Result<SearchIds, TradeError> {
        let mut request = self
            .agent
            .post(format!("{SITE}/api/trade2/search/poe2/{}", encode(league)))
            .header("Content-Type", "application/json");
        if let Some(session) = &self.session {
            request = request.header("Cookie", session.cookie_header());
        }
        let turn = self.search_pacer.before_call()?;
        let reply = request.send(body.to_string())?;
        turn.after_reply(reply.headers());
        parse_search(&body_if_ok(reply)?)
    }

    /// At most 10 ids per call, as the site allows.
    fn fetch(&self, ids: &[String], query_id: &str) -> Result<Vec<Listing>, TradeError> {
        let ids: Vec<String> = ids.iter().map(|id| encode(id)).collect();
        let path = format!(
            "/api/trade2/fetch/{}?query={}",
            ids.join(","),
            encode(query_id)
        );
        let turn = self.fetch_pacer.before_call()?;
        let reply = self.get(&path)?;
        turn.after_reply(reply.headers());
        parse_fetch(&body_if_ok(reply)?)
    }

    /// The site's own page sends X-Requested-With; without it travel is refused with 403.
    fn whisper(&self, token: &str) -> Result<(), TradeError> {
        let mut request = self
            .agent
            .post(format!("{SITE}/api/trade2/whisper"))
            .header("Content-Type", "application/json")
            .header("X-Requested-With", "XMLHttpRequest");
        if let Some(session) = &self.session {
            request = request.header("Cookie", session.cookie_header());
        }
        let turn = self.whisper_pacer.before_call()?;
        let reply = request.send(whisper_body(token))?;
        turn.after_reply(reply.headers());
        body_if_ok(reply)?;
        Ok(())
    }
}

pub(crate) fn whisper_body(token: &str) -> String {
    serde_json::json!({ "token": token }).to_string()
}

fn body_if_ok(mut reply: Response<ureq::Body>) -> Result<String, TradeError> {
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
fn encode(text: &str) -> String {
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
#[path = "client_tests.rs"]
mod tests;
