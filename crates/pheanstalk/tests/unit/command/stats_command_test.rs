//! StatsCommandTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Command/StatsCommandTest.php tests/Unit/Command/CommandTestBase.php

use php2rs_pheanstalk_pheanstalk::command::StatsCommand;
use php2rs_pheanstalk_pheanstalk::contract::Interpret;
use php2rs_pheanstalk_pheanstalk::values::response::{RawResponse, ResponseType};
use rstest::rstest;

use super::command_test_base;

const fn subject() -> StatsCommand {
    StatsCommand
}

/// `SAMPLE`, as the strings `"$key: $value"` interpolates (PHP writes
/// the floats 0.4 and 0.5 as `0.4` and `0.5`).
const SAMPLE: [(&str, &str); 51] = [
    ("current-jobs-urgent", "1"),
    ("current-jobs-ready", "2"),
    ("current-jobs-reserved", "3"),
    ("current-jobs-delayed", "4"),
    ("current-jobs-buried", "5"),
    ("cmd-put", "6"),
    ("cmd-peek", "7"),
    ("cmd-peek-ready", "8"),
    ("cmd-peek-delayed", "9"),
    ("cmd-peek-buried", "10"),
    ("cmd-reserve", "11"),
    ("cmd-use", "12"),
    ("cmd-watch", "13"),
    ("cmd-ignore", "14"),
    ("cmd-delete", "15"),
    ("cmd-release", "16"),
    ("cmd-bury", "17"),
    ("cmd-kick", "18"),
    ("cmd-touch", "46"),
    ("cmd-stats", "19"),
    ("cmd-stats-job", "20"),
    ("cmd-stats-tube", "21"),
    ("cmd-list-tubes", "22"),
    ("cmd-list-tube-used", "23"),
    ("cmd-list-tubes-watched", "24"),
    ("cmd-reserve-with-timeout", "391"),
    ("cmd-pause-tube", "25"),
    ("job-timeouts", "26"),
    ("total-jobs", "27"),
    ("max-job-size", "28"),
    ("current-tubes", "29"),
    ("current-connections", "30"),
    ("current-producers", "31"),
    ("current-workers", "32"),
    ("current-waiting", "33"),
    ("total-connections", "34"),
    ("pid", "35"),
    ("version", "\"1.2\""),
    ("rusage-utime", "0.4"),
    ("rusage-stime", "0.5"),
    ("uptime", "44"),
    ("binlog-oldest-index", "40"),
    ("binlog-current-index", "41"),
    ("binlog-max-size", "42"),
    ("binlog-records-migrated", "45"),
    ("binlog-records-written", "43"),
    ("draining", "true"),
    ("id", "what"),
    ("hostname", "hostname1"),
    ("os", "debian"),
    ("platform", "linux"),
];

/// `createYamlSample(self::SAMPLE)`.
fn create_yaml_sample() -> String {
    SAMPLE
        .iter()
        .flat_map(|(key, value)| [key, ": ", value, "\n"])
        .collect()
}

#[test]
fn testInterpretOk() {
    let stats = subject()
        .interpret(&RawResponse::new(
            ResponseType::Ok,
            None,
            Some(create_yaml_sample().into_bytes()),
        ))
        .unwrap();
    assert_eq!("1.2", stats.version);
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
