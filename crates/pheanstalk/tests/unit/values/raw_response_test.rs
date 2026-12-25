//! RawResponseTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/RawResponseTest.php

use php2rs_pheanstalk_pheanstalk::values::response::{Argument, RawResponse, ResponseType};

#[test]
fn testNumericStringsAreCast() {
    assert_eq!(
        Some(Argument::Int(123)),
        RawResponse::new(ResponseType::DeadlineSoon, Some("123"), None).argument
    );
}

#[test]
fn testTheNumberZeroIsCast() {
    assert_eq!(
        Some(Argument::Int(0)),
        RawResponse::new(ResponseType::Kicked, Some("0"), None).argument
    );
}

#[test]
fn testNull() {
    assert_eq!(None, RawResponse::of(ResponseType::DeadlineSoon).argument);
}

#[test]
fn testString() {
    assert_eq!(
        Some(Argument::String("123a".to_owned())),
        RawResponse::new(ResponseType::DeadlineSoon, Some("123a"), None).argument
    );
}
