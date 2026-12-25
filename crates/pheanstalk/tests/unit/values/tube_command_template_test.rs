//! TubeCommandTemplateTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/TubeCommandTemplateTest.php

use php2rs_pheanstalk_pheanstalk::TubeName;
use php2rs_pheanstalk_pheanstalk::values::tube::TubeCommandTemplate;

#[test]
fn testMissingPlaceholder() {
    assert_eq!(
        "InvalidArgumentException",
        TubeCommandTemplate::new("invalid").unwrap_err().class()
    );
}

#[test]
fn testRender() {
    assert_eq!(
        "this is cool",
        TubeCommandTemplate::new("this is {tube}")
            .unwrap()
            .render(&TubeName::new("cool").unwrap())
    );
}
