//! PutCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/PutCommandTest.php tests/Unit/Command/CommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::PutCommand;
use php2rs_pheanstalk_pheanstalk::contract::{CommandInterface, Interpret};
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use php2rs_pheanstalk_pheanstalk::{Error, JobIdInterface};
use rstest::rstest;

use super::command_test_base;

fn subject() -> PutCommand {
    PutCommand::new("data", 5, 4, 3)
}

#[test]
fn testInterpretBuried() {
    let id = "123123";
    let error = subject()
        .interpret(&RawResponse::new(
            ResponseType::Buried,
            Some("123123"),
            None,
        ))
        .unwrap_err();
    assert_eq!("Pheanstalk\\Exception\\JobBuriedException", error.class());
    assert_eq!(id, error.job_id().unwrap().get_id());
}

#[test]
fn testInterpretExpectedCrlf() {
    assert_eq!(
        Error::ExpectedCrlf,
        subject()
            .interpret(&RawResponse::of(ResponseType::ExpectedCrlf))
            .unwrap_err()
    );
}

#[test]
fn testInterpretDraining() {
    assert_eq!(
        Error::ServerDraining,
        subject()
            .interpret(&RawResponse::of(ResponseType::Draining))
            .unwrap_err()
    );
}

#[test]
fn testInterpretJobTooBig() {
    assert_eq!(
        Error::JobTooBig,
        subject()
            .interpret(&RawResponse::of(ResponseType::JobTooBig))
            .unwrap_err()
    );
}

#[test]
fn testInterpretInserted() {
    let id = "15997";
    assert_eq!(
        id,
        subject()
            .interpret(&RawResponse::new(ResponseType::Inserted, Some(id), None))
            .unwrap()
            .get_id()
    );
}

/// Nine of upstream's rows are `random_bytes(32)`; these are fixed
/// 32-byte strings with every byte value class (made here, not random).
fn random_bytes(seed: u8) -> Vec<u8> {
    (0..32_u8)
        .map(|index| index.wrapping_mul(37).wrapping_add(seed.wrapping_mul(101)))
        .collect()
}

#[rstest]
#[case::d0("ϸϹϻ".as_bytes().to_vec(), 6)]
#[case::d1(vec![0xfe], 1)]
#[case::d2(vec![0xff], 1)]
#[case::d3(vec![0xfe, 0xfe, 0xff, 0xff], 4)]
#[case::d4(vec![0xc0, 0xaf], 2)]
#[case::d5(vec![0xed, 0xa0, 0x80], 3)]
#[case::d6(vec![0xed, 0xa0, 0x80, 0xed, 0xb0, 0x80], 6)]
#[case::d7(random_bytes(1), 32)]
#[case::d8(random_bytes(2), 32)]
#[case::d9(random_bytes(3), 32)]
#[case::d10(random_bytes(4), 32)]
#[case::d11(random_bytes(5), 32)]
#[case::d12(random_bytes(6), 32)]
#[case::d13(random_bytes(7), 32)]
#[case::d14(random_bytes(8), 32)]
#[case::d15(random_bytes(9), 32)]
fn testData(#[case] data: Vec<u8>, #[case] expected_length: usize) {
    let command = PutCommand::new(data.clone(), 5, 5, 4);
    assert_eq!(
        format!("put 5 5 4 {expected_length}"),
        command.get_command_line()
    );
    assert_eq!(Some(data.as_slice()), command.get_data());
}

#[rstest]
#[case::out_of_memory(ResponseType::OutOfMemory)]
#[case::internal_error(ResponseType::InternalError)]
#[case::bad_format(ResponseType::BadFormat)]
#[case::unknown_command(ResponseType::UnknownCommand)]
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
#[case::ok(ResponseType::Ok)]
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(), response_type);
}
