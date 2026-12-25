//! `PheanstalkTestBase` and its `BugfixConnectionTests` trait: the
//! client against a running beanstalkd.
//!
//! Each class gives its client maker ([`Maker`]); every test locks the
//! server ([`set_up`]), so the classes run one test at a time, as
//! PHPUnit does, and drains every tube first. Without `SERVER_HOST`
//! (`UNIX_SERVER_HOST` for the Unix classes) a test returns early, where
//! upstream marks it skipped.
//!
//! Upstream: pda/pheanstalk tests/Integration/PheanstalkTestBase.php tests/Integration/BugfixConnectionTests.php

use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use std::{env, thread};

use php2rs_pheanstalk_pheanstalk::{
    DEFAULT_DELAY, DEFAULT_PRIORITY, DEFAULT_TTR, Error, JobIdInterface, JobState, Pheanstalk,
    PheanstalkManagerInterface, PheanstalkPublisherInterface, PheanstalkSubscriberInterface,
    TubeName,
};

/// `getPheanstalk()` for a host.
pub type Maker = fn(&str) -> Pheanstalk;

/// The server is shared: one test at a time.
static SERVER: Mutex<()> = Mutex::new(());

/// `getHost()`: `SERVER_HOST`, or `UNIX_SERVER_HOST` for a Unix class.
pub fn host(unix: bool) -> Option<String> {
    let name = if unix {
        "UNIX_SERVER_HOST"
    } else {
        "SERVER_HOST"
    };
    env::var(name).ok().filter(|host| !host.is_empty())
}

/// A test's client, with the server locked for the test.
pub struct Subject {
    pub pheanstalk: Pheanstalk,
    _server: MutexGuard<'static, ()>,
}

/// `setUp()`: lock the server and drain every tube. `None` when no host
/// is configured.
pub fn set_up(make: Maker, unix: bool) -> Option<Subject> {
    let host = host(unix)?;
    // A failed test poisons the lock; the next test drains the server
    // anyway.
    if SERVER.is_poisoned() {
        SERVER.clear_poison();
    }
    let server = SERVER.lock().unwrap();
    let pheanstalk = make(&host);
    for tube in pheanstalk.list_tubes().unwrap() {
        pheanstalk.use_tube(&tube).unwrap();
        while let Some(job) = pheanstalk.peek_ready().unwrap() {
            pheanstalk.delete(&job).unwrap();
        }
        while let Some(job) = pheanstalk.peek_buried().unwrap() {
            pheanstalk.delete(&job).unwrap();
        }
        while let Some(job) = pheanstalk.peek_delayed().unwrap() {
            pheanstalk.delete(&job).unwrap();
        }
    }
    drop(pheanstalk);
    // The server drops the drained client's tubes when it sees the close.
    thread::sleep(Duration::from_millis(5));
    Some(Subject {
        pheanstalk: make(&host),
        _server: server,
    })
}

fn tube(name: &str) -> TubeName {
    TubeName::new(name).unwrap()
}

/// `__METHOD__` of a test of this class.
fn method(name: &str) -> String {
    format!("Pheanstalk\\Tests\\Integration\\PheanstalkTestBase::{name}")
}

pub fn testUseTube(pheanstalk: &Pheanstalk, name: &str) {
    pheanstalk.use_tube(&tube(name)).unwrap();
    assert_eq!(name, pheanstalk.list_tube_used().unwrap().value());
    let job_id = pheanstalk
        .put(b"testdata", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    assert_eq!(name, pheanstalk.stats_job(&job_id).unwrap().tube.value());
}

pub fn testListTubesWatched(pheanstalk: &Pheanstalk) {
    assert_eq!(
        vec![tube("default")],
        pheanstalk.list_tubes_watched().unwrap().to_vec()
    );
    pheanstalk.watch(&tube("test")).unwrap();
    assert_eq!(
        vec![tube("default"), tube("test")],
        pheanstalk.list_tubes_watched().unwrap().to_vec()
    );
    pheanstalk.ignore(&tube("default")).unwrap();
    assert_eq!(
        vec![tube("test")],
        pheanstalk.list_tubes_watched().unwrap().to_vec()
    );
}

pub fn testIgnoreLastTube(pheanstalk: &Pheanstalk) {
    assert_eq!(
        Error::NotIgnored,
        pheanstalk.ignore(&tube("default")).unwrap_err()
    );
}

pub fn testPutReserveAndDeleteData(pheanstalk: &Pheanstalk) {
    let put_job = pheanstalk
        .put(
            method("testPutReserveAndDeleteData").as_bytes(),
            DEFAULT_PRIORITY,
            DEFAULT_DELAY,
            DEFAULT_TTR,
        )
        .unwrap();
    // Reserve a job: can't assume it is the one just added.
    let job = pheanstalk.reserve_with_timeout(0).unwrap().unwrap();
    assert_eq!(put_job.get_id(), job.get_id());
    // Delete the reserved job.
    pheanstalk.delete(&job).unwrap();
}

pub fn testRelease(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk
        .put(
            method("testRelease").as_bytes(),
            DEFAULT_PRIORITY,
            DEFAULT_DELAY,
            DEFAULT_TTR,
        )
        .unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    assert_eq!(
        JobState::Reserved,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
    pheanstalk.release(&job_id, 12333, 411).unwrap();
    let job_stats = pheanstalk.stats_job(&job_id).unwrap();
    assert_eq!(JobState::Delayed, job_stats.state);
    assert_eq!(12333, job_stats.priority);
    assert_eq!(411, job_stats.delay);
    pheanstalk.reserve_job(&job_id).unwrap();
    assert_eq!(
        JobState::Reserved,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
    pheanstalk
        .release(&job_id, DEFAULT_PRIORITY, DEFAULT_DELAY)
        .unwrap();
    let job_stats = pheanstalk.stats_job(&job_id).unwrap();
    assert_eq!(
        JobState::Ready,
        job_stats.state,
        "Got state {}",
        job_stats.state.name()
    );
    assert_eq!(0, job_stats.delay);
    assert_eq!(DEFAULT_PRIORITY, job_stats.priority);
}

pub fn testPut(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk
        .put(b"abc", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    assert_eq!(b"abc", pheanstalk.peek(&job_id).unwrap().get_data());
}

pub fn testPutJobTooBig(pheanstalk: &Pheanstalk) {
    let error = pheanstalk
        .put(
            &vec![b'0'; 0x10000],
            DEFAULT_PRIORITY,
            DEFAULT_DELAY,
            DEFAULT_TTR,
        )
        .unwrap_err();
    assert_eq!(Error::JobTooBig, error);
}

pub fn testTouch(pheanstalk: &Pheanstalk) {
    pheanstalk
        .put(method("testTouch").as_bytes(), 1, 0, 10)
        .unwrap();
    let job = pheanstalk.reserve().unwrap();
    assert_eq!(9, pheanstalk.stats_job(&job).unwrap().time_left);
    thread::sleep(Duration::from_secs(1));
    assert_eq!(8, pheanstalk.stats_job(&job).unwrap().time_left);
    pheanstalk.touch(&job).unwrap();
    assert_eq!(9, pheanstalk.stats_job(&job).unwrap().time_left);
}

pub fn testListTubes(pheanstalk: &Pheanstalk) {
    assert_eq!(
        vec![tube("default")],
        pheanstalk.list_tubes().unwrap().to_vec()
    );
    pheanstalk.use_tube(&tube("test1")).unwrap();
    assert_eq!(
        vec![tube("default"), tube("test1")],
        pheanstalk.list_tubes().unwrap().to_vec()
    );
    pheanstalk.watch(&tube("test2")).unwrap();
    assert_eq!(
        vec![tube("default"), tube("test1"), tube("test2")],
        pheanstalk.list_tubes().unwrap().to_vec()
    );
}

pub fn testPeek(pheanstalk: &Pheanstalk) {
    let job_id1 = pheanstalk
        .put(b"test", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    assert_eq!(b"test", pheanstalk.peek(&job_id1).unwrap().get_data());
    // Put a job in an unused tube.
    pheanstalk.use_tube(&tube("testpeek2")).unwrap();
    let job_id2 = pheanstalk
        .put(b"test2", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    pheanstalk.use_tube(&tube("default")).unwrap();
    assert_eq!(b"test2", pheanstalk.peek(&job_id2).unwrap().get_data());
}

pub fn testPeekReady(pheanstalk: &Pheanstalk) {
    pheanstalk.use_tube(&tube("testpeekready")).unwrap();
    let job_id = pheanstalk
        .put(b"test", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    let peeked_job = pheanstalk.peek_ready().unwrap().unwrap();
    assert_eq!(job_id.get_id(), peeked_job.get_id());
}

pub fn testPeekDelayed(pheanstalk: &Pheanstalk) {
    pheanstalk.use_tube(&tube("testpeekdelayed")).unwrap();
    let job_id = pheanstalk.put(b"test", 0, 2, DEFAULT_TTR).unwrap();
    let peeked_job = pheanstalk.peek_delayed().unwrap().unwrap();
    assert_eq!(job_id.get_id(), peeked_job.get_id());
}

pub fn testPeekBuried(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk
        .put(b"test", 0, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    pheanstalk.bury(&job_id, DEFAULT_PRIORITY).unwrap();
    let peeked_job = pheanstalk.peek_buried().unwrap().unwrap();
    assert_eq!(job_id.get_id(), peeked_job.get_id());
}

pub fn testStatsJob(pheanstalk: &Pheanstalk) {
    pheanstalk.use_tube(&tube("teststatsjob")).unwrap();
    let job_id = pheanstalk
        .put(b"test", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    let stats = pheanstalk.stats_job(&job_id).unwrap();
    assert_eq!(job_id.get_id(), stats.id.get_id());
    assert_eq!("teststatsjob", stats.tube.value());
    assert_eq!(JobState::Ready, stats.state);
    assert_eq!(DEFAULT_PRIORITY, stats.priority);
    assert_eq!(DEFAULT_DELAY, stats.delay);
    assert_eq!(DEFAULT_TTR, stats.time_to_release);
    assert_eq!(0, stats.timeouts);
    assert_eq!(0, stats.releases);
    assert_eq!(0, stats.buries);
    assert_eq!(0, stats.kicks);
}

pub fn testStatsTube(pheanstalk: &Pheanstalk) {
    let tube = tube("test-stats-tube");
    pheanstalk.use_tube(&tube).unwrap();
    let stats = pheanstalk.stats_tube(&tube).unwrap();
    assert_eq!(tube, stats.name);
    assert_eq!(0, stats.current_jobs_reserved);
}

pub fn testStatsServer(pheanstalk: &Pheanstalk) {
    pheanstalk.use_tube(&tube("test-stats")).unwrap();
    let stats = pheanstalk.stats().unwrap();
    assert!(stats.pid > 0, "stats should have pid > 0");
    assert!(stats.cmd_use > 0, "stats should have cmd_use > 0");
}

pub fn testPauseTube(pheanstalk: &Pheanstalk) {
    let tube_name = tube("test-pause-tube");
    pheanstalk.use_tube(&tube_name).unwrap();
    pheanstalk.watch(&tube_name).unwrap();
    pheanstalk.ignore(&tube("default")).unwrap();
    let data = method("testPauseTube");
    pheanstalk
        .put(
            data.as_bytes(),
            DEFAULT_PRIORITY,
            DEFAULT_DELAY,
            DEFAULT_TTR,
        )
        .unwrap();
    // Pause: no job from that queue.
    pheanstalk.pause_tube(&tube_name, 60).unwrap();
    assert_eq!(None, pheanstalk.reserve_with_timeout(0).unwrap());
    // Resume: the job.
    pheanstalk.resume_tube(&tube_name).unwrap();
    let response = pheanstalk.reserve_with_timeout(0).unwrap().unwrap();
    assert_eq!(response.get_data(), data.as_bytes());
}

pub fn testKickJob(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk
        .put(b"abc", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    pheanstalk.bury(&job_id, DEFAULT_PRIORITY).unwrap();
    assert_eq!(
        JobState::Buried,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
    pheanstalk.kick_job(&job_id).unwrap();
    assert_eq!(
        JobState::Ready,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
}

pub fn testDeadlineSoonDuringReserveWithTimeout(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    assert_eq!(
        Error::DeadlineSoon,
        pheanstalk.reserve_with_timeout(3).unwrap_err()
    );
}

pub fn testDeadlineSoonDuringReserve(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    assert_eq!(Error::DeadlineSoon, pheanstalk.reserve().unwrap_err());
}

pub fn testNoDeadlineSoonDuringReserveJob(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    let job_id2 = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    // Reserve and release job2 until the server auto releases the first
    // job.
    while pheanstalk.stats_job(&job_id).unwrap().state == JobState::Reserved {
        pheanstalk.reserve_job(&job_id2).unwrap();
        pheanstalk
            .release(&job_id2, DEFAULT_PRIORITY, DEFAULT_DELAY)
            .unwrap();
        thread::sleep(Duration::from_micros(10_000));
    }
    assert_eq!(
        JobState::Ready,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
}

pub fn testNoDeadlineSoonDuringDeleteJob(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    let mut ids: Vec<_> = (0..100)
        .map(|index| {
            pheanstalk.put(
                format!("job{index}").as_bytes(),
                DEFAULT_PRIORITY,
                DEFAULT_DELAY,
                DEFAULT_TTR,
            )
        })
        .collect::<Result<_, _>>()
        .unwrap();
    ids.reverse();
    pheanstalk.reserve_job(&job_id).unwrap();
    while pheanstalk.stats_job(&job_id).unwrap().state == JobState::Reserved {
        let id = ids.pop().unwrap();
        pheanstalk.delete(&id).unwrap();
        thread::sleep(Duration::from_millis(100));
    }
    assert!(ids.len() < 91);
}

pub fn testNoDeadlineSoonDuringDeleteReservedJob(pheanstalk: &Pheanstalk) {
    let job_id = pheanstalk.put(b"abc", 1, 0, 1).unwrap();
    pheanstalk.reserve_job(&job_id).unwrap();
    thread::sleep(Duration::from_millis(100));
    pheanstalk.delete(&job_id).unwrap();
    assert_eq!(
        Error::JobNotFound,
        pheanstalk.stats_job(&job_id).unwrap_err()
    );
}

pub fn testKickKicksDelayedJobWhenNoJobsAreBuried(pheanstalk: &Pheanstalk) {
    assert_eq!(0, pheanstalk.stats().unwrap().current_jobs_buried);
    let job_id = pheanstalk.put(b"abc", 1, 20, 1).unwrap();
    assert_eq!(
        JobState::Delayed,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
    assert_eq!(1, pheanstalk.kick(1).unwrap());
    assert_eq!(
        JobState::Ready,
        pheanstalk.stats_job(&job_id).unwrap().state
    );
}

pub fn testKickWillReturn0WhenNoJobsAreKilled(pheanstalk: &Pheanstalk) {
    assert_eq!(0, pheanstalk.stats().unwrap().current_jobs_buried);
    assert_eq!(0, pheanstalk.kick(1).unwrap());
}

/// `pcntl_signal(SIGALRM, ...)` and `pcntl_alarm(1)` during a reservation
/// of 2 seconds: the handler runs, and the read goes on.
#[cfg(unix)]
#[expect(
    clippy::disallowed_types,
    reason = "signal_hook::flag::register takes the flag as an Arc"
)]
pub fn testSignalsWillNotThrowException(pheanstalk: &Pheanstalk) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use nix::unistd::alarm;
    use signal_hook::consts::SIGALRM;
    use signal_hook::flag::register;
    use signal_hook::low_level::unregister;

    let signal_handled = Arc::new(AtomicBool::new(false));
    let handler = register(SIGALRM, Arc::clone(&signal_handled)).unwrap();
    alarm::set(1);
    let response = pheanstalk.reserve_with_timeout(2);
    alarm::cancel();
    unregister(handler);
    assert!(signal_handled.load(Ordering::SeqCst));
    assert_eq!(None, response.unwrap());
}

/// Issue: `NativeSocket`'s `read()` doesn't work with jobs larger than 8192
/// bytes (<http://github.com/pda/pheanstalk/issues/4>).
pub fn testIssue4ReadingOver8192Bytes(pheanstalk: &Pheanstalk) {
    let length = 8192 * 3;
    let data = vec![b'.'; length];
    let job_id = pheanstalk
        .put(&data, DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
        .unwrap();
    let job = pheanstalk.peek(&job_id).unwrap();
    assert_eq!(data, job.get_data());
}

/// Issue: `NativeSocket`'s `read()` cannot read all the bytes we want at once
/// (<http://github.com/pda/pheanstalk/issues/issue/16>).
pub fn testIssue4ReadingDifferentNumberOfBytes(pheanstalk: &Pheanstalk) {
    let max_length = 10000;
    let delta = vec![b'a'; 1000];
    // Repeated to make the problem more obvious on Linux (it happens
    // randomly).
    for _ in 0..16 {
        let mut message = delta.clone();
        while message.len() < max_length {
            let job_id = pheanstalk
                .put(&message, DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)
                .unwrap();
            let job = pheanstalk.peek(&job_id).unwrap();
            pheanstalk.delete(&job).unwrap();
            assert_eq!(job.get_data(), message.as_slice());
            message.extend_from_slice(&delta);
        }
    }
}
