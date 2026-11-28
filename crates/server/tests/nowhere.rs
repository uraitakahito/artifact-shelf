//! 試験の道具の「だれも待ち受けていない所」（`closed_url`）が、この機械で使えるか（AI-56）。
mod common;

use std::time::{Duration, Instant};

use common::castlist::{NOWHERE, assert_refused, closed_url};

#[test]
fn the_closed_url_is_port_1_and_is_refused_at_once() {
    assert_eq!(closed_url(), "http://127.0.0.1:1");
    let started = Instant::now();
    assert_refused(NOWHERE);
    let took = started.elapsed();
    assert!(
        took < Duration::from_millis(500),
        "断られるまで {took:?} かかった"
    );
}

#[test]
#[should_panic(expected = "で何かが待ち受けている")]
fn a_listener_there_fails_the_test_loudly_instead_of_flaking() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    assert_refused(&listener.local_addr().unwrap().to_string());
}
