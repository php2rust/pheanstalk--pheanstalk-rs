//! `CommandTestBase`: every response type a command does not support is
//! an `UnsupportedResponseException`.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/CommandTestBase.php

use std::fmt::Debug;

use php2rs_pheanstalk_pheanstalk::Error;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};

/// `testUnsupportedResponses()`.
pub fn unsupported_response<C: Interpret>(command: &C, response_type: ResponseType)
where
    C::Output: Debug,
{
    let error = command
        .interpret(&RawResponse::of(response_type))
        .unwrap_err();
    assert_eq!(Error::UnsupportedResponse(Some(response_type)), error);
}
