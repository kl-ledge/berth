use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

use super::*;

fn poll<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

/// A turn that must come at once.
fn reading(limits: &Limits, id: &str) -> Reading {
    match poll(pin!(limits.accept(id).unwrap().turn())) {
        Poll::Ready(reading) => reading,
        Poll::Pending => panic!("{id} waits"),
    }
}

#[test]
fn a_widget_that_reads_too_much_waits_and_no_other_does() {
    let limits = Limits::default();
    let mut held: Vec<_> = (0..READS).map(|_| reading(&limits, "alpha")).collect();
    let mut next = pin!(limits.accept("alpha").unwrap().turn());
    assert!(poll(next.as_mut()).is_pending());
    reading(&limits, "beta");
    held.pop();
    assert!(poll(next.as_mut()).is_ready());
}

#[test]
fn a_widget_with_too_many_requests_is_refused_and_no_other_is() {
    let limits = Limits::default();
    let mut held: Vec<_> = (0..PENDING)
        .map(|_| limits.accept("alpha").unwrap())
        .collect();
    assert!(limits.accept("alpha").is_none());
    assert!(limits.accept("beta").is_some());
    held.pop();
    assert!(limits.accept("alpha").is_some());
}

#[test]
fn a_widget_that_asks_nothing_more_is_forgotten() {
    let limits = Limits::default();
    drop(reading(&limits, "alpha"));
    let _beta = limits.accept("beta");
    assert_eq!(limits.0.lock().unwrap().len(), 1);
}
