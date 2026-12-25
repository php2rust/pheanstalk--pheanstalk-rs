//! ConcreteTubeCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/ConcreteTubeCommandTest.php tests/Unit/Command/CommandTestBase.php tests/Unit/Command/TubeCommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::TubeCommand;
use php2rs_pheanstalk_pheanstalk::contract::{CommandInterface, Interpret};
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType, Success};
use php2rs_pheanstalk_pheanstalk::values::tube::TubeCommandTemplate;
use php2rs_pheanstalk_pheanstalk::{Error, Result, TubeName};
use rstest::rstest;

use super::{command_test_base, tube_command_test_base};

/// The anonymous `TubeCommand` subclass of upstream's test.
struct Concrete {
    tube: TubeName,
}

impl TubeCommand for Concrete {
    fn tube(&self) -> &TubeName {
        &self.tube
    }

    fn get_command_template(&self) -> TubeCommandTemplate {
        TubeCommandTemplate::new("concrete {tube}").unwrap()
    }
}

impl CommandInterface for Concrete {
    fn get_command_line(&self) -> String {
        self.tube_command_line()
    }
}

impl Interpret for Concrete {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        Err(match response.response_type {
            ResponseType::NotFound => Error::tube_not_found_for(&self.tube),
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}

fn subject(tube: Option<&TubeName>) -> Concrete {
    Concrete {
        tube: tube
            .cloned()
            .unwrap_or_else(|| TubeName::new("default").unwrap()),
    }
}

#[test]
fn testInterpretNotFound() {
    tube_command_test_base::interpret_not_found(&subject(None));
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
