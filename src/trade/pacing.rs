use super::TradeError;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use ureq::http::HeaderMap;

/// Longer waits than this stop the search instead of freezing it.
const MAX_PAUSE: Duration = Duration::from_secs(15);

/// Spaces out calls to one trade endpoint by the limits its last reply announced.
#[derive(Debug, Default)]
pub(crate) struct Pacer {
    next_call: Mutex<Option<Instant>>,
}

impl Pacer {
    /// Sleeps until the next call is allowed, or fails when that is more than MAX_PAUSE away.
    pub fn before_call(&self) -> Result<(), TradeError> {
        let next = *self
            .next_call
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let wait = next.map_or(Duration::ZERO, |at| {
            at.saturating_duration_since(Instant::now())
        });
        if wait > MAX_PAUSE {
            return Err(TradeError::RateLimited {
                wait_secs: wait.as_secs().max(1),
            });
        }
        thread::sleep(wait);
        Ok(())
    }

    pub fn after_reply(&self, headers: &HeaderMap) {
        let wait = wait_from_headers(headers);
        *self
            .next_call
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Instant::now() + wait);
    }
}

/// X-Rate-Limit-Rules names each rule, e.g. "Ip,Account"; each has a limits and a -State header.
fn wait_from_headers(headers: &HeaderMap) -> Duration {
    let text = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    };
    text("x-rate-limit-rules")
        .split(',')
        .map(|rule| rule.trim().to_ascii_lowercase())
        .filter(|rule| !rule.is_empty())
        .map(|rule| {
            let limits = text(&format!("x-rate-limit-{rule}"));
            let states = text(&format!("x-rate-limit-{rule}-state"));
            Duration::from_secs(pacing_wait(limits, states))
        })
        .max()
        .unwrap_or(Duration::ZERO)
}

/// Seconds to wait before one more call: an active ban, or a full window ("12:4:10" with state "12:4:0" waits 4).
fn pacing_wait(limits: &str, states: &str) -> u64 {
    limits
        .split(',')
        .zip(states.split(','))
        .map(|(limit, state)| {
            let limit: Vec<u64> = numbers(limit);
            let state: Vec<u64> = numbers(state);
            match (limit.as_slice(), state.as_slice()) {
                (_, [_, _, ban]) if *ban > 0 => *ban,
                ([max, period, _], [count, _, _]) if count >= max => *period,
                _ => 0,
            }
        })
        .max()
        .unwrap_or(0)
}

fn numbers(part: &str) -> Vec<u64> {
    part.split(':')
        .filter_map(|n| n.trim().parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: &str = "12:4:10,16:12:300,50:300:300";

    #[test]
    fn one_call_used_needs_no_wait() {
        assert_eq!(pacing_wait(LIMITS, "1:4:0,1:12:0,1:300:0"), 0);
    }

    #[test]
    fn eleven_of_12_in_4_s_needs_no_wait() {
        assert_eq!(pacing_wait(LIMITS, "11:4:0,11:12:0,11:300:0"), 0);
    }

    #[test]
    fn twelve_of_12_in_4_s_waits_4() {
        assert_eq!(pacing_wait(LIMITS, "12:4:0,12:12:0,12:300:0"), 4);
    }

    #[test]
    fn sixteen_of_16_in_12_s_waits_12() {
        assert_eq!(pacing_wait(LIMITS, "3:4:0,16:12:0,16:300:0"), 12);
    }

    #[test]
    fn an_active_10_s_ban_waits_10() {
        assert_eq!(pacing_wait(LIMITS, "13:4:10,13:12:0,13:300:0"), 10);
    }

    #[test]
    fn missing_headers_need_no_wait() {
        assert_eq!(wait_from_headers(&HeaderMap::new()), Duration::ZERO);
    }

    #[test]
    fn the_slower_of_ip_and_account_rules_wins() {
        let mut headers = HeaderMap::new();
        headers.insert("x-rate-limit-rules", "Ip,Account".parse().unwrap());
        headers.insert("x-rate-limit-ip", "12:4:10".parse().unwrap());
        headers.insert("x-rate-limit-ip-state", "1:4:0".parse().unwrap());
        headers.insert("x-rate-limit-account", "6:4:10".parse().unwrap());
        headers.insert("x-rate-limit-account-state", "6:4:0".parse().unwrap());

        assert_eq!(wait_from_headers(&headers), Duration::from_secs(4));
    }
}
