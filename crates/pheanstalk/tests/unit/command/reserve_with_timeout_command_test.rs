//! ReserveWithTimeoutCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/ReserveWithTimeoutCommandTest.php tests/Unit/Command/CommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::ReserveWithTimeoutCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use php2rs_pheanstalk_pheanstalk::{Error, JobIdInterface};
use rstest::rstest;

use super::command_test_base;

const fn subject() -> ReserveWithTimeoutCommand {
    ReserveWithTimeoutCommand::new(15)
}

#[test]
fn testInterpretDeadlineSoon() {
    assert_eq!(
        Error::DeadlineSoon,
        subject()
            .interpret(&RawResponse::of(ResponseType::DeadlineSoon))
            .unwrap_err()
    );
}

#[test]
fn testInterpretTimedOut() {
    // `Success` upstream.
    assert_eq!(
        None,
        subject()
            .interpret(&RawResponse::of(ResponseType::TimedOut))
            .unwrap()
    );
}

#[test]
fn testInterpretReserved() {
    let id = "000112312311";
    let data = b"    random stuff".to_vec();
    let job = subject()
        .interpret(&RawResponse::new(
            ResponseType::Reserved,
            Some(id),
            Some(data.clone()),
        ))
        .unwrap();
    let job = job.unwrap();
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
#[case::deleted(ResponseType::Deleted)]
#[case::not_found(ResponseType::NotFound)]
#[case::released(ResponseType::Released)]
#[case::watching(ResponseType::Watching)]
#[case::not_ignored(ResponseType::NotIgnored)]
#[case::found(ResponseType::Found)]
#[case::kicked(ResponseType::Kicked)]
#[case::ok(ResponseType::Ok)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(), response_type);
}
