//! IgnoreCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/IgnoreCommandTest.php tests/Unit/Command/CommandTestBase.php tests/Unit/Command/TubeCommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::IgnoreCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use php2rs_pheanstalk_pheanstalk::{Error, TubeName};
use rstest::rstest;

use super::{command_test_base, tube_command_test_base};

fn subject(tube: Option<&TubeName>) -> IgnoreCommand {
    let default = TubeName::new("default").unwrap();
    IgnoreCommand::new(tube.unwrap_or(&default))
}

#[test]
fn testInterpretWatching() {
    let watching = subject(None)
        .interpret(&RawResponse::new(ResponseType::Watching, Some("5"), None))
        .unwrap();
    assert_eq!(5, watching);
}

#[test]
fn testInterpretNotIgnored() {
    let error = subject(None)
        .interpret(&RawResponse::of(ResponseType::NotIgnored))
        .unwrap_err();
    assert_eq!(Error::NotIgnored, error);
}

#[test]
fn testInterpretNotFound() {
    // NOT_FOUND is not a response of this command: nothing to check.
}

#[rstest]
#[case::d0("5")]
#[case::d1("12345678901234562222222323112312312312312312312312312312312312321312312313212378900")]
#[case::d2("00001123")]
#[case::d3("ab-cdef")]
#[case::d4("$abc")]
#[case::d5("ab(14$--_.4")]
fn testCommandLineIncludesTubeName(#[case] tube_name: &str) {
    tube_command_test_base::command_line_includes_tube_name(
        &subject(Some(&TubeName::new(tube_name).unwrap())),
        tube_name,
    );
}

#[rstest]
#[case::out_of_memory(ResponseType::OutOfMemory)]
#[case::internal_error(ResponseType::InternalError)]
#[case::draining(ResponseType::Draining)]
#[case::bad_format(ResponseType::BadFormat)]
#[case::unknown_command(ResponseType::UnknownCommand)]
#[case::inserted(ResponseType::Inserted)]
#[case::buried(ResponseType::Buried)]
#[case::expected_crlf(ResponseType::ExpectedCrlf)]
#[case::job_too_big(ResponseType::JobTooBig)]
#[case::using(ResponseType::Using)]
#[case::deadline_soon(ResponseType::DeadlineSoon)]
#[case::reserved(ResponseType::Reserved)]
#[case::deleted(ResponseType::Deleted)]
#[case::not_found(ResponseType::NotFound)]
#[case::released(ResponseType::Released)]
#[case::found(ResponseType::Found)]
#[case::kicked(ResponseType::Kicked)]
#[case::ok(ResponseType::Ok)]
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(None), response_type);
}
