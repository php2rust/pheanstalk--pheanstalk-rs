//! JobCommandTemplateTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/JobCommandTemplateTest.php

use php2rs_pheanstalk_pheanstalk::JobId;
use php2rs_pheanstalk_pheanstalk::values::job::JobCommandTemplate;

#[test]
fn testMissingPlaceholder() {
    assert_eq!(
        "InvalidArgumentException",
        JobCommandTemplate::new("invalid").unwrap_err().class()
    );
}

#[test]
fn testRender() {
    assert_eq!(
        "test 123",
        JobCommandTemplate::new("test {id}")
            .unwrap()
            .render(&JobId::new(123).unwrap())
    );
}
