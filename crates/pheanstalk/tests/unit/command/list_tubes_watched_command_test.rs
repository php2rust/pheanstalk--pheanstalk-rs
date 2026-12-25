//! ListTubesWatchedCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/ListTubesWatchedCommandTest.php tests/Unit/Command/CommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::ListTubesWatchedCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use rstest::rstest;

use super::command_test_base;

const fn subject() -> ListTubesWatchedCommand {
    ListTubesWatchedCommand
}

#[test]
fn testInterpretOk() {
    let data = b"    - abc\n    - ab-cwf\n    - $(a.4)((b".to_vec();
    let tube_names = subject()
        .interpret(&RawResponse::new(ResponseType::Ok, None, Some(data)))
        .unwrap()
        .to_vec();
    assert_eq!("abc", tube_names[0].value());
    assert_eq!("ab-cwf", tube_names[1].value());
    assert_eq!("$(a.4)((b", tube_names[2].value());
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
#[case::watching(ResponseType::Watching)]
#[case::not_ignored(ResponseType::NotIgnored)]
#[case::found(ResponseType::Found)]
#[case::kicked(ResponseType::Kicked)]
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(), response_type);
}
