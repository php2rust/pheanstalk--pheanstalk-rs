//! TubeNotFoundExceptionTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Exception/TubeNotFoundExceptionTest.php

use php2rs_pheanstalk_pheanstalk::{Error, TubeName};
use rstest::rstest;

#[rstest]
#[case::d0(
    Error::tube_not_found(""),
    "Tube \"[unknown]\" not found.",
    "[unknown]"
)]
#[case::d1(Error::tube_not_found("Custom message"), "Custom message", "[unknown]")]
#[case::d2(Error::tube_not_found_for(&TubeName::new("foo").unwrap()), "Tube \"foo\" not found.", "foo")]
fn testMessageAndTubeAreAsExpected(
    #[case] exception: Error,
    #[case] expected_message: &str,
    #[case] expected_tube: &str,
) {
    assert_eq!(expected_message, exception.message());
    assert_eq!(Some(expected_tube), exception.tube());
}
