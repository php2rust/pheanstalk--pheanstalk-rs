//! PeekCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/PeekCommandTest.php tests/Unit/Command/CommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::PeekCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use php2rs_pheanstalk_pheanstalk::{JobIdInterface, JobState};
use rstest::rstest;

use super::command_test_base;

fn subject() -> PeekCommand {
    PeekCommand::new(JobState::Ready).unwrap()
}

#[test]
fn testPeekReserved() {
    let error = PeekCommand::new(JobState::Reserved).unwrap_err();
    assert_eq!("InvalidArgumentException", error.class());
}

#[test]
fn testInterpretNotFound() {
    let result = subject()
        .interpret(&RawResponse::of(ResponseType::NotFound))
        .unwrap();
    // `Success` upstream.
    assert_eq!(None, result);
}

#[test]
fn testInterpretFound() {
    let data = b"    bacdefwf\n    afwwefawaw".to_vec();
    let id = "123141515151325132515";
    let result = subject()
        .interpret(&RawResponse::new(
            ResponseType::Found,
            Some(id),
            Some(data.clone()),
        ))
        .unwrap();
    let job = result.unwrap();
    assert_eq!(id, job.get_id());
    assert_eq!(data, job.get_data());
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
#[case::released(ResponseType::Released)]
#[case::watching(ResponseType::Watching)]
#[case::not_ignored(ResponseType::NotIgnored)]
#[case::kicked(ResponseType::Kicked)]
#[case::ok(ResponseType::Ok)]
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(), response_type);
}
