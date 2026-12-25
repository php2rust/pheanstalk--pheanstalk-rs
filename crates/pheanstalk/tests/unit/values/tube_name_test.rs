//! TubeNameTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/TubeNameTest.php

use php2rs_pheanstalk_pheanstalk::TubeName;
use rstest::rstest;

#[test]
fn testNameTooLong() {
    TubeName::new(&"a".repeat(200)).unwrap();
    assert_eq!(
        "InvalidArgumentException",
        TubeName::new(&"a".repeat(201)).unwrap_err().class()
    );
}

#[test]
fn testStartingWithHyphen() {
    TubeName::new("ab-test").unwrap();
    assert_eq!(
        "InvalidArgumentException",
        TubeName::new("-test").unwrap_err().class()
    );
}

#[test]
fn testUtf8() {
    assert_eq!(
        "InvalidArgumentException",
        TubeName::new("WЁЇrd").unwrap_err().class()
    );
}

#[test]
fn testDefault() {
    assert_eq!("default", TubeName::default_tube().value());
}

#[rstest]
#[case::d0(TubeName::new("abcd"), "abcd")]
#[case::d1(TubeName::new("a/b/b/c/d"), "a/b/b/c/d")]
#[case::d2(TubeName::from_int(1123), "1123")]
fn testName(#[case] tube: php2rs_pheanstalk_pheanstalk::Result<TubeName>, #[case] name: &str) {
    let tube = tube.unwrap();
    assert_eq!(name, tube.value());
    assert_eq!(name, tube.to_string());
}
