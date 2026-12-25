//! JobStatsTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/JobStatsTest.php

use php2rs_pheanstalk_pheanstalk::JobStats;
use php2rs_pheanstalk_pheanstalk::parser::{Dictionary, YamlValue};
use rstest::rstest;

fn sample() -> Dictionary {
    [
        ("id", YamlValue::Int(123)),
        ("tube", YamlValue::from("tube")),
        ("state", YamlValue::from("reserved")),
        ("pri", YamlValue::Int(154)),
        ("age", YamlValue::Int(12)),
        ("delay", YamlValue::Int(13)),
        ("ttr", YamlValue::Int(15)),
        ("time-left", YamlValue::Int(0)),
        ("file", YamlValue::Int(14)),
        ("reserves", YamlValue::Int(13)),
        ("timeouts", YamlValue::Int(51)),
        ("releases", YamlValue::Int(13)),
        ("buries", YamlValue::Int(1)),
        ("kicks", YamlValue::Int(1)),
    ]
    .into_iter()
    .collect()
}

#[test]
fn testThatInvalidTypesThrowClientExceptions() {
    let data = sample();
    let stats = JobStats::from_beanstalk_array(&data).unwrap();
    let int = |key: &str| data.get(key).unwrap().to_int();
    assert_eq!(int("pri"), stats.priority);
    assert_eq!(int("age"), stats.age);
    assert_eq!(int("delay"), stats.delay);
    assert_eq!(int("ttr"), stats.time_to_release);
    assert_eq!(int("time-left"), stats.time_left);
    assert_eq!(int("file"), stats.file);
    assert_eq!(int("reserves"), stats.reserves);
    assert_eq!(int("timeouts"), stats.timeouts);
    assert_eq!(int("releases"), stats.releases);
    assert_eq!(int("buries"), stats.buries);
    assert_eq!(int("kicks"), stats.kicks);
}

#[rstest]
fn testMissingKey(#[values(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13)] index: usize) {
    let mut copy = sample();
    let key = copy.keys().nth(index).unwrap().to_owned();
    copy.remove(&key);
    assert_eq!(
        "InvalidArgumentException",
        JobStats::from_beanstalk_array(&copy).unwrap_err().class()
    );
}

#[test]
fn testInvalidState() {
    let mut data = sample();
    data.insert("state", "invalid_state");
    assert_eq!(
        "InvalidArgumentException",
        JobStats::from_beanstalk_array(&data).unwrap_err().class()
    );
}
