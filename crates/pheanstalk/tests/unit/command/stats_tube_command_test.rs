//! StatsTubeCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/StatsTubeCommandTest.php tests/Unit/Command/CommandTestBase.php tests/Unit/Command/TubeCommandTestBase.php

use php2rs_pheanstalk_pheanstalk::TubeName;
use php2rs_pheanstalk_pheanstalk::command::StatsTubeCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use rstest::rstest;

use super::{command_test_base, tube_command_test_base};

fn subject(tube: Option<&TubeName>) -> StatsTubeCommand {
    let default = TubeName::new("default").unwrap();
    StatsTubeCommand::new(tube.unwrap_or(&default))
}

const SAMPLE: [(&str, &str); 14] = [
    ("name", "tubename"),
    ("current-jobs-urgent", "1"),
    ("current-jobs-ready", "2"),
    ("current-jobs-reserved", "3"),
    ("current-jobs-delayed", "4"),
    ("current-jobs-buried", "5"),
    ("total-jobs", "6"),
    ("current-using", "7"),
    ("current-waiting", "11"),
    ("current-watching", "12"),
    ("pause", "13"),
    ("cmd-delete", "14"),
    ("cmd-pause-tube", "15"),
    ("pause-time-left", "16"),
];

/// `createYamlSample()`: `[...SAMPLE, ...$overrides]` as `key: value`
/// lines (an override keeps the key's place).
fn create_yaml_sample(overrides: &[(&str, &str)]) -> String {
    SAMPLE
        .iter()
        .flat_map(|(key, value)| {
            let value = overrides
                .iter()
                .find(|(name, _)| name == key)
                .map_or(*value, |(_, value)| *value);
            [*key, ": ", value, "\n"]
        })
        .collect()
}

#[test]
fn testInterpretOk() {
    let yaml = create_yaml_sample(&[("name", "tube-123.a(true$story)")]);
    let tube_stats = subject(None)
        .interpret(&RawResponse::new(
            ResponseType::Ok,
            None,
            Some(yaml.into_bytes()),
        ))
        .unwrap();
    assert_eq!("tube-123.a(true$story)", tube_stats.name.value());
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
#[case::timed_out(ResponseType::TimedOut)]
#[case::touched(ResponseType::Touched)]
#[case::paused(ResponseType::Paused)]
fn testUnsupportedResponses(#[case] response_type: ResponseType) {
    command_test_base::unsupported_response(&subject(None), response_type);
}
