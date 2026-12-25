//! ReserveJobCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/ReserveJobCommandTest.php tests/Unit/Command/CommandTestBase.php tests/Unit/Command/JobCommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::ReserveJobCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use php2rs_pheanstalk_pheanstalk::{JobId, JobIdInterface};
use rstest::rstest;

use super::{command_test_base, job_command_test_base};

fn subject(job_id: Option<&JobId>) -> ReserveJobCommand {
    let default = JobId::new(5).unwrap();
    ReserveJobCommand::new(job_id.unwrap_or(&default))
}

#[test]
fn testInterpretReserved() {
    let job = subject(None)
        .interpret(&RawResponse::new(
            ResponseType::Reserved,
            Some("5"),
            Some(b"abcdef".to_vec()),
        ))
        .unwrap();
    assert_eq!("5", job.get_id());
    assert_eq!(b"abcdef", job.get_data());
}

#[test]
fn testInterpretNotFound() {
    job_command_test_base::interpret_not_found(&subject(None));
}

#[rstest]
#[case::d0("5")]
#[case::d1("12345678901234562222222323112312312312312312312312312312312312321312312313212378900")]
#[case::d2("00001123")]
fn testCommandLineIncludesId(#[case] id: &str) {
    job_command_test_base::command_line_includes_id(&subject(Some(&JobId::new(id).unwrap())), id);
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
#[case::deleted(ResponseType::Deleted)]
#[case::released(ResponseType::Released)]
#[case::watching(ResponseType::Watching)]
#[case::not_ignored(ResponseType::NotIgnored)]
#[case::found(ResponseType::Found)]
#[case::kicked(ResponseType::Kicked)]
#[case::ok(ResponseType::Ok)]
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(None), response_type);
}
