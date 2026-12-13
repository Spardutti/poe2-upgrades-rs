use super::*;
use std::sync::mpsc;
use std::sync::{Arc, Barrier};

const REPLY_AFTER: Duration = Duration::from_millis(300);

fn call_and_reply(pacer: &Pacer, start: &Barrier) -> Instant {
    start.wait();
    let turn = pacer.before_call().unwrap();
    let got_turn = Instant::now();
    thread::sleep(REPLY_AFTER);
    turn.after_reply(&HeaderMap::new());
    got_turn
}

#[test]
fn a_second_call_fired_together_waits_for_the_first_reply() {
    let pacer = Arc::new(Pacer::default());
    let start = Arc::new(Barrier::new(2));

    let callers: Vec<_> = (0..2)
        .map(|_| {
            let (pacer, start) = (pacer.clone(), start.clone());
            thread::spawn(move || call_and_reply(&pacer, &start))
        })
        .collect();
    let mut turns: Vec<Instant> = callers.into_iter().map(|c| c.join().unwrap()).collect();
    turns.sort();
    let gap = turns[1] - turns[0];

    assert!(gap >= REPLY_AFTER, "both calls went at once: {gap:?}");
}

fn a_20_s_ban() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-rate-limit-rules", "Ip".parse().unwrap());
    headers.insert("x-rate-limit-ip", "12:4:20".parse().unwrap());
    headers.insert("x-rate-limit-ip-state", "13:4:20".parse().unwrap());
    headers
}

#[test]
fn every_waiting_call_fails_fast_when_the_reply_announces_a_long_ban() {
    let pacer = Arc::new(Pacer::default());
    let turn = pacer.before_call().unwrap();
    let (done, finished) = mpsc::channel();
    for _ in 0..2 {
        let (pacer, done) = (pacer.clone(), done.clone());
        thread::spawn(move || done.send(pacer.before_call().is_err()).unwrap());
    }
    thread::sleep(Duration::from_millis(100));

    turn.after_reply(&a_20_s_ban());
    let first = finished.recv_timeout(Duration::from_secs(2));
    let second = finished.recv_timeout(Duration::from_secs(2));

    assert_eq!((first, second), (Ok(true), Ok(true)));
}

#[test]
fn a_turn_dropped_without_a_reply_lets_the_next_call_go() {
    let pacer = Arc::new(Pacer::default());
    drop(pacer.before_call().unwrap());
    let (done, finished) = mpsc::channel();

    let next = pacer.clone();
    thread::spawn(move || done.send(next.before_call().is_ok()).unwrap());

    assert_eq!(finished.recv_timeout(Duration::from_secs(2)), Ok(true));
}
