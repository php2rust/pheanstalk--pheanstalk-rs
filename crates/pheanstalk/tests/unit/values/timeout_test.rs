//! TimeoutTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/TimeoutTest.php

use php2rs_pheanstalk_pheanstalk::Timeout;
use rstest::rstest;

#[rstest]
#[case::d0(0, 0)]
#[case::d1(0, 0)]
#[case::d2(0, 200)]
#[case::d3(100, 0)]
#[case::d4(100, 0)]
#[case::d5(100, 200)]
fn testConstructorWitValidArgumentsCreatesInstance(
    #[case] seconds: i64,
    #[case] micro_seconds: i64,
) {
    let timeout = Timeout::new(seconds, micro_seconds).unwrap();
    assert_eq!(seconds, timeout.seconds());
    assert_eq!(micro_seconds, timeout.micro_seconds());
}

#[rstest]
#[case::d0(0, -200)]
#[case::d1(-100, 0)]
#[case::d2(-100, 0)]
#[case::d3(-100, -200)]
fn testConstructorWitInvalidArgumentsThrowsException(
    #[case] seconds: i64,
    #[case] micro_seconds: i64,
) {
    assert_eq!(
        "InvalidArgumentException",
        Timeout::new(seconds, micro_seconds).unwrap_err().class()
    );
}

#[test]
fn testToFloat() {
    assert!((Timeout::new(1, 500_000).unwrap().to_float() - 1.5).abs() < f64::EPSILON);
}

#[test]
fn testToArray() {
    assert_eq!(
        [("sec", 1), ("usec", 500_000)],
        Timeout::new(1, 500_000).unwrap().to_array()
    );
}

#[test]
fn testAddNullReturnsSameValue() {
    let timeout = Timeout::new(1, 500_000).unwrap().add(None);
    assert_eq!([("sec", 1), ("usec", 500_000)], timeout.to_array());
}

#[test]
fn testAddWithNoMsReturnsExpectedValue() {
    let timeout = Timeout::new(1, 500_000)
        .unwrap()
        .add(Some(&Timeout::new(2, 0).unwrap()));
    assert_eq!([("sec", 3), ("usec", 500_000)], timeout.to_array());
}

#[test]
fn testAddWithNotOverflowingMsReturnsExpectedValue() {
    let timeout = Timeout::new(1, 500_000)
        .unwrap()
        .add(Some(&Timeout::new(2, 200_000).unwrap()));
    assert_eq!([("sec", 3), ("usec", 700_000)], timeout.to_array());
}

#[test]
fn testAddWithOverflowingMsReturnsExpectedValue() {
    let timeout = Timeout::new(1, 500_000)
        .unwrap()
        .add(Some(&Timeout::new(2, 800_000).unwrap()));
    assert_eq!([("sec", 4), ("usec", 300_000)], timeout.to_array());
}
