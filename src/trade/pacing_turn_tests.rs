use super::*;
use std::sync::mpsc;
use std::sync::{Arc, Barrier};

const REPLY_AFTER: Duration = Duration::from_millis(300);

fn call_and_reply(pacer: &Pacer, start: &Barrier) -> Duration {
    start.wait();
    let began = Instant::now();
    let turn = pacer.before_call().unwrap();
    let waited = began.elapsed();
    thread::sleep(REPLY_AFTER);
    turn.after_reply(&HeaderMap::new());
    waited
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
    let slower = callers.into_iter().map(|c| c.join().unwrap()).max();

    assert!(
        slower.unwrap() >= REPLY_AFTER,
        "both calls went at once: {slower:?}"
    );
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
