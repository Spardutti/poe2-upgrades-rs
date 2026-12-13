use super::TradeError;
use serde::{Deserialize, Serialize};

const DEFAULT_WAIT_SECS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct League {
    pub id: String,
    pub text: String,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct SearchIds {
    #[serde(rename = "id")]
    pub query_id: String,
    #[serde(rename = "result")]
    pub ids: Vec<String>,
    pub total: u32,
}

#[derive(Debug, Deserialize)]
struct LeaguesReply {
    result: Vec<LeagueEntry>,
}

#[derive(Debug, Deserialize)]
struct LeagueEntry {
    id: String,
    text: String,
    realm: String,
}

#[derive(Debug, Deserialize)]
struct ErrorReply {
    error: ErrorBody,
}

#[derive(Debug, Deserialize)]
struct ErrorBody {
    message: String,
}

pub(crate) fn parse_search(body: &str) -> Result<SearchIds, TradeError> {
    Ok(serde_json::from_str(body)?)
}

/// PoE2 leagues only, in the site's order.
pub(crate) fn parse_leagues(body: &str) -> Result<Vec<League>, TradeError> {
    let reply: LeaguesReply = serde_json::from_str(body)?;
    Ok(reply
        .result
        .into_iter()
        .filter(|entry| entry.realm == "poe2")
        .map(|entry| League {
            id: entry.id,
            text: entry.text,
        })
        .collect())
}

/// 429 waits Retry-After seconds (60 when missing); a "too complex" message is TooComplex; the rest is Status.
pub(crate) fn status_error(status: u16, retry_after: Option<&str>, body: &str) -> TradeError {
    if status == 429 {
        let wait_secs = retry_after.and_then(|value| value.trim().parse().ok());
        return TradeError::RateLimited {
            wait_secs: wait_secs.unwrap_or(DEFAULT_WAIT_SECS),
        };
    }
    let message = serde_json::from_str::<ErrorReply>(body)
        .map_or_else(|_| format!("HTTP {status}"), |reply| reply.error.message);
    if message.starts_with("Query is too complex") {
        return TradeError::TooComplex;
    }
    TradeError::Status { status, message }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_reply_with_2_ids_keeps_query_id_ids_and_total() {
        let body = r#"{"id":"q1","complexity":19,"result":["a","b"],"total":540}"#;

        let expected = SearchIds {
            query_id: "q1".to_owned(),
            ids: vec!["a".to_owned(), "b".to_owned()],
            total: 540,
        };
        assert_eq!(parse_search(body).unwrap(), expected);
    }

    #[test]
    fn leagues_fixture_gives_4_poe2_leagues_conquerors_first() {
        let body = include_str!("../../tests/fixtures/trade_leagues.json");

        let ids: Vec<String> = parse_leagues(body)
            .unwrap()
            .into_iter()
            .map(|l| l.id)
            .collect();

        assert_eq!(
            ids,
            [
                "Conquerors of Wraeclast",
                "HC Conquerors of Wraeclast",
                "Standard",
                "Hardcore"
            ]
        );
    }

    #[test]
    fn a_league_of_another_realm_is_dropped() {
        let body = r#"{"result":[{"id":"Std","realm":"pc","text":"Std"}]}"#;

        assert_eq!(parse_leagues(body).unwrap(), []);
    }

    #[test]
    fn status_429_with_retry_after_30_is_rate_limited_30() {
        assert!(matches!(
            status_error(429, Some("30"), ""),
            TradeError::RateLimited { wait_secs: 30 }
        ));
    }

    #[test]
    fn status_429_without_retry_after_waits_60() {
        assert!(matches!(
            status_error(429, None, ""),
            TradeError::RateLimited { wait_secs: 60 }
        ));
    }

    #[test]
    fn status_400_query_is_too_complex_is_too_complex() {
        let body = r#"{"error":{"code":2,"message":"Query is too complex. Please reduce the amount of filters used.\nLogging in will increase this limit."}}"#;

        assert!(matches!(
            status_error(400, None, body),
            TradeError::TooComplex
        ));
    }

    #[test]
    fn status_400_other_message_is_status_400_with_that_message() {
        let body = r#"{"error":{"code":2,"message":"Invalid query"}}"#;

        assert!(matches!(
            status_error(400, None, body),
            TradeError::Status { status: 400, message } if message == "Invalid query"
        ));
    }

    #[test]
    fn status_503_with_html_body_is_status_503_http_503() {
        assert!(matches!(
            status_error(503, None, "<html>"),
            TradeError::Status { status: 503, message } if message == "HTTP 503"
        ));
    }
}
