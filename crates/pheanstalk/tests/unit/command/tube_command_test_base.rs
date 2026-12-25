//! `TubeCommandTestBase`: `NOT_FOUND` and the command line of a tube
//! command.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/TubeCommandTestBase.php

use std::fmt::Debug;

use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use regex::Regex;

/// `testInterpretNotFound()` of a command that answers `NOT_FOUND`.
pub fn interpret_not_found<C: Interpret>(command: &C)
where
    C::Output: Debug,
{
    let error = command
        .interpret(&RawResponse::of(ResponseType::NotFound))
        .unwrap_err();
    assert_eq!(
        "Pheanstalk\\Exception\\TubeNotFoundException",
        error.class()
    );
    assert_eq!("Tube \"default\" not found.", error.message());
}

/// `testCommandLineIncludesTubeName()`.
pub fn command_line_includes_tube_name<C: Interpret>(command: &C, tube_name: &str) {
    let command_line = command.get_command_line();
    assert!(
        command_line.contains(tube_name),
        "{command_line} names {tube_name}"
    );
    // PCRE's ASCII `\s` and `\d`.
    assert!(
        Regex::new(r"^[a-z\-]+[\t\n\x0B\x0C\r ]+.+([\t\n\x0B\x0C\r ]+.+)?$")
            .unwrap()
            .is_match(&command_line),
        "{command_line}"
    );
}
