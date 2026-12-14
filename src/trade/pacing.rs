use super::TradeError;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use ureq::http::HeaderMap;

/// Longer waits than this stop the search instead of freezing it.
const MAX_PAUSE: Duration = Duration::from_secs(15);

/// Spaces out calls to one trade endpoint by the limits its last reply announced.
#[derive(Debug, Default)]
pub(crate) struct Pacer {
    state: Mutex<PacerState>,
    turn_freed: Condvar,
}

#[derive(Debug, Default)]
struct PacerState {
    next_call: Option<Instant>,
    in_flight: bool,
    users_waiting: usize,
}

/// The right to make one call; dropping it without a reply frees the turn and keeps the old pace.
#[derive(Debug)]
pub(crate) struct Turn<'a> {
    pacer: &'a Pacer,
}

impl Pacer {
    /// Waits for the call in flight, then sleeps until the next call is allowed.
    pub fn before_call(&self) -> Result<Turn<'_>, TradeError> {
        let mut state = self.lock();
        state.users_waiting += 1;
        state = self.wait_until(state, |state| !state.in_flight);
        state.users_waiting -= 1;
        self.claim(state)
    }

    /// Like before_call, but every user call waiting for a turn goes first.
    pub fn before_background_call(&self) -> Result<Turn<'_>, TradeError> {
        let state = self.wait_until(self.lock(), |state| {
            !state.in_flight && state.users_waiting == 0
        });
        self.claim(state)
    }

    fn wait_until<'a>(
        &'a self,
        mut state: MutexGuard<'a, PacerState>,
        free: impl Fn(&PacerState) -> bool,
    ) -> MutexGuard<'a, PacerState> {
        while !free(&state) {
            state = self
                .turn_freed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state
    }

    fn claim(&self, mut state: MutexGuard<'_, PacerState>) -> Result<Turn<'_>, TradeError> {
        let wait = state.next_call.map_or(Duration::ZERO, |at| {
            at.saturating_duration_since(Instant::now())
        });
        if wait > MAX_PAUSE {
            self.turn_freed.notify_all();
            return Err(TradeError::RateLimited {
                wait_secs: wait.as_secs().max(1),
            });
        }
        state.in_flight = true;
        drop(state);
        thread::sleep(wait);
        Ok(Turn { pacer: self })
    }

    fn lock(&self) -> MutexGuard<'_, PacerState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Turn<'_> {
    pub fn after_reply(self, headers: &HeaderMap) {
        let wait = wait_from_headers(headers);
        self.pacer.lock().next_call = Some(Instant::now() + wait);
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.pacer.lock().in_flight = false;
        self.pacer.turn_freed.notify_all();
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

#[cfg(test)]
#[path = "pacing_turn_tests.rs"]
mod turn_tests;
