//! TubeStatsTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/TubeStatsTest.php

use php2rs_pheanstalk_pheanstalk::TubeStats;
use php2rs_pheanstalk_pheanstalk::parser::{Dictionary, YamlValue};
use rstest::rstest;

fn sample() -> Dictionary {
    [
        ("name", YamlValue::from("tubename")),
        ("current-jobs-urgent", YamlValue::Int(1)),
        ("current-jobs-ready", YamlValue::Int(2)),
        ("current-jobs-reserved", YamlValue::Int(3)),
        ("current-jobs-delayed", YamlValue::Int(4)),
        ("current-jobs-buried", YamlValue::Int(5)),
        ("total-jobs", YamlValue::Int(6)),
        ("current-using", YamlValue::Int(7)),
        ("current-waiting", YamlValue::Int(11)),
        ("current-watching", YamlValue::Int(12)),
        ("pause", YamlValue::Int(13)),
        ("cmd-delete", YamlValue::Int(14)),
        ("cmd-pause-tube", YamlValue::Int(15)),
        ("pause-time-left", YamlValue::Int(16)),
    ]
    .into_iter()
    .collect()
}

#[test]
fn testThatInvalidTypesThrowClientExceptions() {
    let data = sample();
    let stats = TubeStats::from_beanstalk_array(&data).unwrap();
    let int = |key: &str| data.get(key).unwrap().to_int();
    assert_eq!("tubename", stats.name.value());
    assert_eq!(int("current-jobs-urgent"), stats.current_jobs_urgent);
    assert_eq!(int("current-jobs-ready"), stats.current_jobs_ready);
    assert_eq!(int("current-jobs-reserved"), stats.current_jobs_reserved);
    assert_eq!(int("current-jobs-delayed"), stats.current_jobs_delayed);
    assert_eq!(int("current-jobs-buried"), stats.current_jobs_buried);
    assert_eq!(int("total-jobs"), stats.total_jobs);
    assert_eq!(int("current-using"), stats.current_using);
    assert_eq!(int("current-waiting"), stats.current_waiting);
    assert_eq!(int("current-watching"), stats.current_watching);
    assert_eq!(int("pause"), stats.pause);
    assert_eq!(int("cmd-delete"), stats.cmd_delete);
    assert_eq!(int("cmd-pause-tube"), stats.cmd_pause_tube);
    assert_eq!(int("pause-time-left"), stats.pause_time_left);
}

#[test]
fn testTubeName() {
    let mut data = sample();
    data.insert("name", "a-$test");
    assert_eq!(
        "a-$test",
        TubeStats::from_beanstalk_array(&data).unwrap().name.value()
    );
}

#[rstest]
fn testMissingKey(#[values(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13)] index: usize) {
    let mut copy = sample();
    let key = copy.keys().nth(index).unwrap().to_owned();
    copy.remove(&key);
    assert_eq!(
        "InvalidArgumentException",
        TubeStats::from_beanstalk_array(&copy).unwrap_err().class()
    );
}
