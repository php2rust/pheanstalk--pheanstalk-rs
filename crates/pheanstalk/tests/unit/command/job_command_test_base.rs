//! `JobCommandTestBase`: `NOT_FOUND` and the command line of a job
//! command.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/JobCommandTestBase.php

use std::fmt::Debug;

use php2rs_pheanstalk_pheanstalk::Error;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use regex::Regex;

/// `testInterpretNotFound()`.
pub fn interpret_not_found<C: Interpret>(command: &C)
where
    C::Output: Debug,
{
    assert_eq!(
        Error::JobNotFound,
        command
            .interpret(&RawResponse::of(ResponseType::NotFound))
            .unwrap_err()
    );
}

/// `testCommandLineIncludesId()`.
pub fn command_line_includes_id<C: Interpret>(command: &C, id: &str) {
    let command_line = command.get_command_line();
    assert!(command_line.contains(id), "{command_line} names {id}");
    // PCRE's ASCII `\s` and `\d`.
    assert!(
        Regex::new(r"^[a-z\-]+[\t\n\x0B\x0C\r ]+[0-9]+([\t\n\x0B\x0C\r ]+.+)?$")
            .unwrap()
            .is_match(&command_line),
        "{command_line}"
    );
}
