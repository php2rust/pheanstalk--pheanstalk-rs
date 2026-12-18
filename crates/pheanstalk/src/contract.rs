//! Pheanstalk's interfaces.
//!
//! `CommandInterface` is split in two: [`CommandInterface`] (the command
//! line and, for `CommandWithDataInterface`, the data; object safe, for
//! the connection) and [`Interpret`] (the typed result). The client
//! interfaces take `&self`: a client shares its connection, which locks
//! its socket. Upstream's default arguments are the `DEFAULT_*`
//! constants, passed explicitly.
//!
//! Upstream: pda/pheanstalk src/Contract/CommandInterface.php src/Contract/CommandWithDataInterface.php src/Contract/DispatcherInterface.php src/Contract/PheanstalkClientInterface.php src/Contract/PheanstalkManagerInterface.php src/Contract/PheanstalkPublisherInterface.php src/Contract/PheanstalkSubscriberInterface.php src/Contract/SocketFactoryInterface.php src/Contract/SocketInterface.php

use std::fmt::Debug;

use crate::exception::Result;
use crate::values::job::{Job, JobId, JobIdInterface, JobStats};
use crate::values::response::RawResponse;
use crate::values::server_stats::ServerStats;
use crate::values::timeout::Timeout;
use crate::values::tube::{TubeList, TubeName, TubeStats};

/// `CommandInterface::getCommandLine()` and
/// `CommandWithDataInterface::getData()`.
pub trait CommandInterface {
    /// `getCommandLine()`.
    fn get_command_line(&self) -> String;

    /// `getData()` of a `CommandWithDataInterface`; `None` for the other
    /// commands.
    fn get_data(&self) -> Option<&[u8]> {
        None
    }
}

/// `CommandInterface::interpret()`.
pub trait Interpret: CommandInterface {
    /// What the command answers.
    type Output;

    /// `interpret()`.
    fn interpret(&self, response: &RawResponse) -> Result<Self::Output>;
}

/// `DispatcherInterface`.
pub trait DispatcherInterface {
    /// `dispatch()`.
    fn dispatch(&self, command: &dyn CommandInterface) -> Result<RawResponse>;
}

/// `SocketInterface`: a connected socket. Its `Debug` output starts with
/// the implementation's name (`SocketSocket`, ...).
pub trait SocketInterface: Debug + Send {
    /// `write()`: all of `data`.
    fn write(&mut self, data: &[u8]) -> Result<()>;

    /// `read()`: exactly `length` bytes.
    fn read(&mut self, length: usize) -> Result<Vec<u8>>;

    /// `getLine()`: one line, right-trimmed, waiting up to the receive
    /// timeout plus `read_timeout`.
    fn get_line(&mut self, read_timeout: Option<&Timeout>) -> Result<Vec<u8>>;

    /// `disconnect()`.
    fn disconnect(&mut self);
}

/// `SocketFactoryInterface::DEFAULT_PORT`.
pub const DEFAULT_PORT: u16 = 11300;

/// `SocketFactoryInterface`.
pub trait SocketFactoryInterface: Send + Sync {
    /// `create()`: a socket connected and ready for reading and writing.
    fn create(&self) -> Result<Box<dyn SocketInterface>>;
}

/// `PheanstalkPublisherInterface::DEFAULT_DELAY`: no delay.
pub const DEFAULT_DELAY: i64 = 0;
/// `PheanstalkPublisherInterface::DEFAULT_PRIORITY`: most urgent 0, least
/// urgent 4294967295.
pub const DEFAULT_PRIORITY: i64 = 1024;
/// `PheanstalkPublisherInterface::DEFAULT_TTR`: one minute.
pub const DEFAULT_TTR: i64 = 60;

/// `PheanstalkClientInterface`.
pub trait PheanstalkClientInterface {
    /// `disconnect()`.
    fn disconnect(&self);
}

/// `PheanstalkManagerInterface`.
pub trait PheanstalkManagerInterface: PheanstalkClientInterface {
    /// `kick()`: the number of jobs kicked.
    fn kick(&self, max: i64) -> Result<i64>;
    /// `kickJob()`.
    fn kick_job(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `listTubes()`.
    fn list_tubes(&self) -> Result<TubeList>;
    /// `pauseTube()`.
    fn pause_tube(&self, tube: &TubeName, delay: i64) -> Result<()>;
    /// `resumeTube()`.
    fn resume_tube(&self, tube: &TubeName) -> Result<()>;
    /// `peek()`.
    fn peek(&self, job: &dyn JobIdInterface) -> Result<Job>;
    /// `peekReady()`.
    fn peek_ready(&self) -> Result<Option<Job>>;
    /// `peekDelayed()`.
    fn peek_delayed(&self) -> Result<Option<Job>>;
    /// `peekBuried()`.
    fn peek_buried(&self) -> Result<Option<Job>>;
    /// `statsJob()`.
    fn stats_job(&self, job: &dyn JobIdInterface) -> Result<JobStats>;
    /// `statsTube()`.
    fn stats_tube(&self, tube: &TubeName) -> Result<TubeStats>;
    /// `stats()`.
    fn stats(&self) -> Result<ServerStats>;
}

/// `PheanstalkPublisherInterface`.
pub trait PheanstalkPublisherInterface: PheanstalkClientInterface {
    /// `listTubeUsed()`.
    fn list_tube_used(&self) -> Result<TubeName>;
    /// `put()`.
    fn put(&self, data: &[u8], priority: i64, delay: i64, time_to_release: i64) -> Result<JobId>;
    /// `useTube()`.
    fn use_tube(&self, tube: &TubeName) -> Result<()>;
}

/// `PheanstalkSubscriberInterface`.
pub trait PheanstalkSubscriberInterface: PheanstalkClientInterface {
    /// `delete()`.
    fn delete(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `ignore()`: the number of tubes still watched.
    fn ignore(&self, tube: &TubeName) -> Result<i64>;
    /// `listTubesWatched()`.
    fn list_tubes_watched(&self) -> Result<TubeList>;
    /// `release()`.
    fn release(&self, job: &dyn JobIdInterface, priority: i64, delay: i64) -> Result<()>;
    /// `reserve()`.
    fn reserve(&self) -> Result<Job>;
    /// `bury()`.
    fn bury(&self, job: &dyn JobIdInterface, priority: i64) -> Result<()>;
    /// `reserveJob()`.
    fn reserve_job(&self, job: &dyn JobIdInterface) -> Result<Job>;
    /// `reserveWithTimeout()`: `None` when it timed out.
    fn reserve_with_timeout(&self, timeout: i64) -> Result<Option<Job>>;
    /// `touch()`.
    fn touch(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `watch()`: the number of tubes watched.
    fn watch(&self, tube: &TubeName) -> Result<i64>;
}
