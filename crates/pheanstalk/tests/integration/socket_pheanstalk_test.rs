//! SocketPheanstalkTest.php: [`pheanstalk_test_base`] over the `SOCKET` socket implementation (`SERVER_HOST`).
//!
//! Upstream: pda/pheanstalk tests/Integration/SocketPheanstalkTest.php tests/Integration/PheanstalkTestBase.php tests/Integration/BugfixConnectionTests.php tests/Integration/ConstructWithConnectionObjectTests.php

use std::time::Instant;

use php2rs_pheanstalk_pheanstalk::connection::SharedConnection;
use php2rs_pheanstalk_pheanstalk::contract::SocketFactoryInterface;
use php2rs_pheanstalk_pheanstalk::{
    Connection, Pheanstalk, SocketFactory, SocketImplementation, Timeout,
};
use rstest::rstest;

use super::construct_with_connection_object_tests;
use super::pheanstalk_test_base::{self as base, set_up};

const UNIX: bool = false;

/// `getConnection()`.
fn get_connection(host: &str) -> Connection {
    Connection::new(Box::new(SocketFactory::new(
        host,
        11300,
        Some(SocketImplementation::Socket),
        Some(Timeout::new(1, 0).unwrap()),
        None,
        None,
    )))
}

/// `getPheanstalk()` of `ConstructWithConnectionObjectTests`.
fn get_pheanstalk(host: &str) -> Pheanstalk {
    Pheanstalk::new(SharedConnection::new(get_connection(host)))
}

#[rstest]
#[case::d0("random$test")]
#[case::d1("110234")]
#[case::d2("0.5")]
fn testUseTube(#[case] name: &str) {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testUseTube(&subject.pheanstalk, name);
    }
}

#[test]
fn testListTubesWatched() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testListTubesWatched(&subject.pheanstalk);
    }
}

#[test]
fn testIgnoreLastTube() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testIgnoreLastTube(&subject.pheanstalk);
    }
}

#[test]
fn testPutReserveAndDeleteData() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPutReserveAndDeleteData(&subject.pheanstalk);
    }
}

#[test]
fn testRelease() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testRelease(&subject.pheanstalk);
    }
}

#[test]
fn testPut() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPut(&subject.pheanstalk);
    }
}

#[test]
fn testPutJobTooBig() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPutJobTooBig(&subject.pheanstalk);
    }
}

#[test]
fn testTouch() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testTouch(&subject.pheanstalk);
    }
}

#[test]
fn testListTubes() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testListTubes(&subject.pheanstalk);
    }
}

#[test]
fn testPeek() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPeek(&subject.pheanstalk);
    }
}

#[test]
fn testPeekReady() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPeekReady(&subject.pheanstalk);
    }
}

#[test]
fn testPeekDelayed() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPeekDelayed(&subject.pheanstalk);
    }
}

#[test]
fn testPeekBuried() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPeekBuried(&subject.pheanstalk);
    }
}

#[test]
fn testStatsJob() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testStatsJob(&subject.pheanstalk);
    }
}

#[test]
fn testStatsTube() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testStatsTube(&subject.pheanstalk);
    }
}

#[test]
fn testStatsServer() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testStatsServer(&subject.pheanstalk);
    }
}

#[test]
fn testPauseTube() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testPauseTube(&subject.pheanstalk);
    }
}

#[test]
fn testKickJob() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testKickJob(&subject.pheanstalk);
    }
}

#[test]
fn testDeadlineSoonDuringReserveWithTimeout() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testDeadlineSoonDuringReserveWithTimeout(&subject.pheanstalk);
    }
}

#[test]
fn testDeadlineSoonDuringReserve() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testDeadlineSoonDuringReserve(&subject.pheanstalk);
    }
}

#[test]
fn testNoDeadlineSoonDuringReserveJob() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testNoDeadlineSoonDuringReserveJob(&subject.pheanstalk);
    }
}

#[test]
fn testNoDeadlineSoonDuringDeleteJob() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testNoDeadlineSoonDuringDeleteJob(&subject.pheanstalk);
    }
}

#[test]
fn testNoDeadlineSoonDuringDeleteReservedJob() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testNoDeadlineSoonDuringDeleteReservedJob(&subject.pheanstalk);
    }
}

#[test]
fn testKickKicksDelayedJobWhenNoJobsAreBuried() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testKickKicksDelayedJobWhenNoJobsAreBuried(&subject.pheanstalk);
    }
}

#[test]
fn testKickWillReturn0WhenNoJobsAreKilled() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testKickWillReturn0WhenNoJobsAreKilled(&subject.pheanstalk);
    }
}

#[cfg(unix)]
#[test]
fn testSignalsWillNotThrowException() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testSignalsWillNotThrowException(&subject.pheanstalk);
    }
}

#[test]
fn testIssue4ReadingOver8192Bytes() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testIssue4ReadingOver8192Bytes(&subject.pheanstalk);
    }
}

#[test]
fn testIssue4ReadingDifferentNumberOfBytes() {
    if let Some(subject) = set_up(get_pheanstalk, UNIX) {
        base::testIssue4ReadingDifferentNumberOfBytes(&subject.pheanstalk);
    }
}

#[test]
fn testDispatchCommandAfterDisconnect() {
    let subject = set_up(get_pheanstalk, UNIX);
    if let (Some(_), Some(host)) = (&subject, base::host(UNIX)) {
        construct_with_connection_object_tests::dispatch_command_after_disconnect(&get_connection(
            &host,
        ));
    }
}

#[test]
fn testConnectTimeout() {
    if set_up(get_pheanstalk, UNIX).is_none() {
        return;
    }
    // A non routable IP address forces a connection timeout.
    let start = Instant::now();
    let factory = SocketFactory::new(
        "240.0.0.1",
        11300,
        Some(SocketImplementation::Socket),
        Some(Timeout::new(1, 1).unwrap()),
        None,
        None,
    );
    let error = factory.create().unwrap_err();
    assert!(start.elapsed().as_secs_f64() >= 1.0);
    assert_eq!("Pheanstalk\\Exception\\ConnectionException", error.class());
    assert!(
        error.message().contains("Connection failed or timed out"),
        "{}",
        error.message()
    );
}
