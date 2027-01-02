//! `ServerStats`: the answer of `stats`.
//!
//! Upstream: pda/pheanstalk src/Values/ServerStats.php

use crate::exception::{Error, Result};
use crate::parser::{Dictionary, YamlValue};
use crate::values::job::type_error;

/// `ServerStats`: the answer of `stats`. Each `cmd_*` field is the number of
/// those commands since the server started.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    missing_docs,
    reason = "a field without a comment has a clear name, that of upstream's property"
)]
pub struct ServerStats {
    /// Ready jobs with a priority below 1024.
    pub current_jobs_urgent: i64,
    pub current_jobs_ready: i64,
    pub current_jobs_reserved: i64,
    pub current_jobs_delayed: i64,
    pub current_jobs_buried: i64,
    pub cmd_put: i64,
    pub cmd_peek: i64,
    pub cmd_peek_ready: i64,
    pub cmd_peek_delayed: i64,
    pub cmd_reserve_with_timeout: i64,
    pub cmd_peek_buried: i64,
    pub cmd_reserve: i64,
    pub cmd_use: i64,
    pub cmd_watch: i64,
    pub cmd_ignore: i64,
    pub cmd_delete: i64,
    pub cmd_release: i64,
    pub cmd_bury: i64,
    pub cmd_kick: i64,
    pub cmd_stats: i64,
    pub cmd_stats_job: i64,
    pub cmd_stats_tube: i64,
    pub cmd_list_tubes: i64,
    pub cmd_list_tube_used: i64,
    pub cmd_list_tubes_watched: i64,
    pub cmd_pause_tube: i64,
    /// How many times a worker did not finish a job in time.
    pub job_timeouts: i64,
    /// Jobs created since the server started.
    pub total_jobs: i64,
    /// The largest permitted size of the data of a job, in bytes.
    pub max_job_size: i64,
    pub current_tubes: i64,
    pub current_connections: i64,
    /// Open connections that sent a `put` command.
    pub current_producers: i64,
    /// Open connections that sent a `reserve` command.
    pub current_workers: i64,
    /// Connections that wait for a job in a `reserve` command.
    pub current_waiting: i64,
    pub total_connections: i64,
    pub pid: i64,
    pub version: String,
    /// User CPU time of the server process, in seconds.
    pub rusage_utime: f64,
    /// System CPU time of the server process, in seconds.
    pub rusage_stime: f64,
    /// The index of the oldest binlog file that the current jobs need.
    pub binlog_oldest_index: i64,
    /// The index of the binlog file in use; 0 without a binlog.
    pub binlog_current_index: i64,
    /// The size in bytes at which the server starts a new binlog file.
    pub binlog_max_size: i64,
    pub binlog_records_written: i64,
    /// Whether the server is in drain mode, in which it accepts no new jobs.
    pub draining: bool,
    /// A random id that the server makes each time it starts.
    pub id: String,
    pub hostname: String,
    pub os: String,
    /// The architecture of the machine.
    pub platform: String,
    pub cmd_touch: i64,
    /// Seconds since the server started.
    pub uptime: i64,
    /// Records written again when the server made the binlog smaller.
    pub binlog_records_migrated: i64,
}

/// `ServerStats::KEYS`, in upstream's order.
const KEYS: [&str; 51] = [
    "current-jobs-urgent",
    "current-jobs-ready",
    "current-jobs-reserved",
    "current-jobs-delayed",
    "current-jobs-buried",
    "cmd-put",
    "cmd-peek",
    "cmd-peek-ready",
    "cmd-peek-delayed",
    "cmd-peek-buried",
    "cmd-reserve",
    "cmd-reserve-with-timeout",
    "cmd-delete",
    "cmd-release",
    "cmd-use",
    "cmd-watch",
    "cmd-ignore",
    "cmd-bury",
    "cmd-kick",
    "cmd-touch",
    "cmd-stats",
    "cmd-stats-job",
    "cmd-stats-tube",
    "cmd-list-tubes",
    "cmd-list-tube-used",
    "cmd-list-tubes-watched",
    "cmd-pause-tube",
    "job-timeouts",
    "total-jobs",
    "max-job-size",
    "current-tubes",
    "current-connections",
    "current-producers",
    "current-workers",
    "current-waiting",
    "total-connections",
    "pid",
    "version",
    "rusage-utime",
    "rusage-stime",
    "uptime",
    "binlog-oldest-index",
    "binlog-current-index",
    "binlog-records-migrated",
    "binlog-records-written",
    "binlog-max-size",
    "draining",
    "id",
    "hostname",
    "os",
    "platform",
];

impl ServerStats {
    /// `ServerStats::fromBeanstalkArray()`: every key is passed to the
    /// constructor by name, under `strict_types` (an `int` goes into a
    /// `float`; any other type mismatch is PHP's `\TypeError`, for the
    /// first parameter in declaration order).
    #[expect(
        clippy::too_many_lines,
        reason = "one line for each of the 51 constructor arguments"
    )]
    pub fn from_beanstalk_array(data: &Dictionary) -> Result<Self> {
        // Check that all expected keys are there.
        for key in KEYS {
            if data.get(key).is_none() {
                return Err(Error::InvalidArgument(format!(
                    "Data array is missing expected key {key}"
                )));
            }
        }
        let value = |key: &str| data.get(key).cloned().unwrap_or(YamlValue::Int(0));
        Ok(Self {
            current_jobs_urgent: int_argument(
                1,
                "currentJobsUrgent",
                &value("current-jobs-urgent"),
            )?,
            current_jobs_ready: int_argument(2, "currentJobsReady", &value("current-jobs-ready"))?,
            current_jobs_reserved: int_argument(
                3,
                "currentJobsReserved",
                &value("current-jobs-reserved"),
            )?,
            current_jobs_delayed: int_argument(
                4,
                "currentJobsDelayed",
                &value("current-jobs-delayed"),
            )?,
            current_jobs_buried: int_argument(
                5,
                "currentJobsBuried",
                &value("current-jobs-buried"),
            )?,
            cmd_put: int_argument(6, "cmdPut", &value("cmd-put"))?,
            cmd_peek: int_argument(7, "cmdPeek", &value("cmd-peek"))?,
            cmd_peek_ready: int_argument(8, "cmdPeekReady", &value("cmd-peek-ready"))?,
            cmd_peek_delayed: int_argument(9, "cmdPeekDelayed", &value("cmd-peek-delayed"))?,
            cmd_reserve_with_timeout: int_argument(
                10,
                "cmdReserveWithTimeout",
                &value("cmd-reserve-with-timeout"),
            )?,
            cmd_peek_buried: int_argument(11, "cmdPeekBuried", &value("cmd-peek-buried"))?,
            cmd_reserve: int_argument(12, "cmdReserve", &value("cmd-reserve"))?,
            cmd_use: int_argument(13, "cmdUse", &value("cmd-use"))?,
            cmd_watch: int_argument(14, "cmdWatch", &value("cmd-watch"))?,
            cmd_ignore: int_argument(15, "cmdIgnore", &value("cmd-ignore"))?,
            cmd_delete: int_argument(16, "cmdDelete", &value("cmd-delete"))?,
            cmd_release: int_argument(17, "cmdRelease", &value("cmd-release"))?,
            cmd_bury: int_argument(18, "cmdBury", &value("cmd-bury"))?,
            cmd_kick: int_argument(19, "cmdKick", &value("cmd-kick"))?,
            cmd_stats: int_argument(20, "cmdStats", &value("cmd-stats"))?,
            cmd_stats_job: int_argument(21, "cmdStatsJob", &value("cmd-stats-job"))?,
            cmd_stats_tube: int_argument(22, "cmdStatsTube", &value("cmd-stats-tube"))?,
            cmd_list_tubes: int_argument(23, "cmdListTubes", &value("cmd-list-tubes"))?,
            cmd_list_tube_used: int_argument(24, "cmdListTubeUsed", &value("cmd-list-tube-used"))?,
            cmd_list_tubes_watched: int_argument(
                25,
                "cmdListTubesWatched",
                &value("cmd-list-tubes-watched"),
            )?,
            cmd_pause_tube: int_argument(26, "cmdPauseTube", &value("cmd-pause-tube"))?,
            job_timeouts: int_argument(27, "jobTimeouts", &value("job-timeouts"))?,
            total_jobs: int_argument(28, "totalJobs", &value("total-jobs"))?,
            max_job_size: int_argument(29, "maxJobSize", &value("max-job-size"))?,
            current_tubes: int_argument(30, "currentTubes", &value("current-tubes"))?,
            current_connections: int_argument(
                31,
                "currentConnections",
                &value("current-connections"),
            )?,
            current_producers: int_argument(32, "currentProducers", &value("current-producers"))?,
            current_workers: int_argument(33, "currentWorkers", &value("current-workers"))?,
            current_waiting: int_argument(34, "currentWaiting", &value("current-waiting"))?,
            total_connections: int_argument(35, "totalConnections", &value("total-connections"))?,
            pid: int_argument(36, "pid", &value("pid"))?,
            version: string_argument(37, "version", &value("version"))?,
            rusage_utime: float_argument(38, "rusageUtime", &value("rusage-utime"))?,
            rusage_stime: float_argument(39, "rusageStime", &value("rusage-stime"))?,
            binlog_oldest_index: int_argument(
                40,
                "binlogOldestIndex",
                &value("binlog-oldest-index"),
            )?,
            binlog_current_index: int_argument(
                41,
                "binlogCurrentIndex",
                &value("binlog-current-index"),
            )?,
            binlog_max_size: int_argument(42, "binlogMaxSize", &value("binlog-max-size"))?,
            binlog_records_written: int_argument(
                43,
                "binlogRecordsWritten",
                &value("binlog-records-written"),
            )?,
            draining: bool_argument(44, "draining", &value("draining"))?,
            id: string_argument(45, "id", &value("id"))?,
            hostname: string_argument(46, "hostname", &value("hostname"))?,
            os: string_argument(47, "os", &value("os"))?,
            platform: string_argument(48, "platform", &value("platform"))?,
            cmd_touch: int_argument(49, "cmdTouch", &value("cmd-touch"))?,
            uptime: int_argument(50, "uptime", &value("uptime"))?,
            binlog_records_migrated: int_argument(
                51,
                "binlogRecordsMigrated",
                &value("binlog-records-migrated"),
            )?,
        })
    }
}

const CONSTRUCTOR: &str = "Pheanstalk\\Values\\ServerStats::__construct()";

fn int_argument(position: usize, name: &str, value: &YamlValue) -> Result<i64> {
    match value {
        YamlValue::Int(value) => Ok(*value),
        other => Err(type_error(CONSTRUCTOR, position, name, "int", other)),
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "PHP passes an int to a float parameter"
)]
fn float_argument(position: usize, name: &str, value: &YamlValue) -> Result<f64> {
    match value {
        YamlValue::Float(value) => Ok(*value),
        YamlValue::Int(value) => Ok(*value as f64),
        other => Err(type_error(CONSTRUCTOR, position, name, "float", other)),
    }
}

fn string_argument(position: usize, name: &str, value: &YamlValue) -> Result<String> {
    match value {
        YamlValue::String(value) => Ok(value.clone()),
        other => Err(type_error(CONSTRUCTOR, position, name, "string", other)),
    }
}

fn bool_argument(position: usize, name: &str, value: &YamlValue) -> Result<bool> {
    match value {
        YamlValue::Bool(value) => Ok(*value),
        other => Err(type_error(CONSTRUCTOR, position, name, "bool", other)),
    }
}
