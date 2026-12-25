//! ServerStatsTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/ServerStatsTest.php

use php2rs_pheanstalk_pheanstalk::ServerStats;
use php2rs_pheanstalk_pheanstalk::parser::{Dictionary, YamlValue};
use rstest::rstest;

fn sample() -> Dictionary {
    let values: [(&str, YamlValue); 51] = [
        ("current-jobs-urgent", 1.into()),
        ("current-jobs-ready", 2.into()),
        ("current-jobs-reserved", 3.into()),
        ("current-jobs-delayed", 4.into()),
        ("current-jobs-buried", 5.into()),
        ("cmd-put", 6.into()),
        ("cmd-peek", 7.into()),
        ("cmd-peek-ready", 8.into()),
        ("cmd-peek-delayed", 9.into()),
        ("cmd-peek-buried", 10.into()),
        ("cmd-reserve", 11.into()),
        ("cmd-use", 12.into()),
        ("cmd-watch", 13.into()),
        ("cmd-ignore", 14.into()),
        ("cmd-delete", 15.into()),
        ("cmd-release", 16.into()),
        ("cmd-bury", 17.into()),
        ("cmd-kick", 18.into()),
        ("cmd-touch", 46.into()),
        ("cmd-stats", 19.into()),
        ("cmd-stats-job", 20.into()),
        ("cmd-stats-tube", 21.into()),
        ("cmd-list-tubes", 22.into()),
        ("cmd-list-tube-used", 23.into()),
        ("cmd-list-tubes-watched", 24.into()),
        ("cmd-reserve-with-timeout", 391.into()),
        ("cmd-pause-tube", 25.into()),
        ("job-timeouts", 26.into()),
        ("total-jobs", 27.into()),
        ("max-job-size", 28.into()),
        ("current-tubes", 29.into()),
        ("current-connections", 30.into()),
        ("current-producers", 31.into()),
        ("current-workers", 32.into()),
        ("current-waiting", 33.into()),
        ("total-connections", 34.into()),
        ("pid", 35.into()),
        ("version", "1.2".into()),
        ("rusage-utime", 0.4.into()),
        ("rusage-stime", 0.5.into()),
        ("uptime", 44.into()),
        ("binlog-oldest-index", 40.into()),
        ("binlog-current-index", 41.into()),
        ("binlog-max-size", 42.into()),
        ("binlog-records-migrated", 45.into()),
        ("binlog-records-written", 43.into()),
        ("draining", false.into()),
        ("id", "what".into()),
        ("hostname", "hostname1".into()),
        ("os", "debian".into()),
        ("platform", "linux".into()),
    ];
    values.into_iter().collect()
}

#[rstest]
fn testMissingKey(
    #[values(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
        48, 49, 50
    )]
    index: usize,
) {
    let mut copy = sample();
    let key = copy.keys().nth(index).unwrap().to_owned();
    copy.remove(&key);
    assert_eq!(
        "InvalidArgumentException",
        ServerStats::from_beanstalk_array(&copy)
            .unwrap_err()
            .class()
    );
}

#[test]
fn testHappyPath() {
    let stats = ServerStats::from_beanstalk_array(&sample()).unwrap();
    assert!((stats.rusage_utime - 0.4).abs() < f64::EPSILON);
}
