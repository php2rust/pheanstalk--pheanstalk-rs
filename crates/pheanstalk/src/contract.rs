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

/// `DispatcherInterface`: sends a command and returns the response of the
/// server.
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

/// `SocketFactoryInterface::DEFAULT_PORT`: the port of beanstalkd.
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
/// `PheanstalkPublisherInterface::DEFAULT_TTR`: 60 seconds.
pub const DEFAULT_TTR: i64 = 60;

/// `PheanstalkClientInterface`: what each client can do.
pub trait PheanstalkClientInterface {
    /// `disconnect()`: closes the connection. The server makes the jobs that
    /// this connection reserved ready again. The next command opens a new
    /// connection, which uses and watches only the tube `default`.
    fn disconnect(&self);
}

/// `PheanstalkManagerInterface`: the commands that look at the queue and
/// repair it.
pub trait PheanstalkManagerInterface: PheanstalkClientInterface {
    /// `kick()`: moves at most `max` jobs of the used tube into the ready
    /// queue: the buried jobs or, when there are none, the delayed jobs.
    /// Returns the number of jobs moved.
    fn kick(&self, max: i64) -> Result<i64>;
    /// `kickJob()`: moves one buried or delayed job into the ready queue of
    /// its tube.
    fn kick_job(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `listTubes()`: all the tubes of the server.
    fn list_tubes(&self) -> Result<TubeList>;
    /// `pauseTube()`: for `delay` seconds, no job of the tube can be
    /// reserved.
    fn pause_tube(&self, tube: &TubeName, delay: i64) -> Result<()>;
    /// `resumeTube()`: ends the pause of the tube.
    fn resume_tube(&self, tube: &TubeName) -> Result<()>;
    /// `peek()`: reads a job by its id, without reserving it.
    fn peek(&self, job: &dyn JobIdInterface) -> Result<Job>;
    /// `peekReady()`: the next ready job of the used tube, without reserving
    /// it.
    fn peek_ready(&self) -> Result<Option<Job>>;
    /// `peekDelayed()`: the delayed job of the used tube with the shortest
    /// time left.
    fn peek_delayed(&self) -> Result<Option<Job>>;
    /// `peekBuried()`: the next buried job of the used tube.
    fn peek_buried(&self) -> Result<Option<Job>>;
    /// `statsJob()`: the state and the counters of one job.
    fn stats_job(&self, job: &dyn JobIdInterface) -> Result<JobStats>;
    /// `statsTube()`: the counters of one tube.
    fn stats_tube(&self, tube: &TubeName) -> Result<TubeStats>;
    /// `stats()`: the counters and the settings of the server.
    fn stats(&self) -> Result<ServerStats>;
}

/// `PheanstalkPublisherInterface`: the commands of a producer, which puts
/// jobs into a tube.
pub trait PheanstalkPublisherInterface: PheanstalkClientInterface {
    /// `listTubeUsed()`: the tube into which [`put()`](Self::put) puts jobs.
    fn list_tube_used(&self) -> Result<TubeName>;
    /// `put()`: puts a job into the used tube and returns its id.
    ///
    /// `priority` is from 0 (the most urgent) to 4294967295. `delay` is the
    /// time in seconds before the job is ready. `time_to_release` is the time
    /// in seconds that a worker has for the job after it reserves it; then
    /// the server makes the job ready again. The server uses 1 second when it
    /// is 0.
    ///
    /// The `DEFAULT_*` constants of this crate have the default values of
    /// PHP.
    fn put(&self, data: &[u8], priority: i64, delay: i64, time_to_release: i64) -> Result<JobId>;
    /// `useTube()`: selects the tube for the next [`put()`](Self::put).
    /// Without it, the tube is `default`. The server creates a tube that does
    /// not exist.
    fn use_tube(&self, tube: &TubeName) -> Result<()>;
}

/// `PheanstalkSubscriberInterface`: the commands of a worker, which reserves
/// jobs and then deletes, releases or buries them.
pub trait PheanstalkSubscriberInterface: PheanstalkClientInterface {
    /// `delete()`: removes a job from the server. A worker does this when the
    /// job is done.
    fn delete(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `ignore()`: stops watching a tube. Returns the number of tubes still
    /// watched. The last watched tube cannot be ignored: that is
    /// [`Error::NotIgnored`](crate::Error::NotIgnored).
    fn ignore(&self, tube: &TubeName) -> Result<i64>;
    /// `listTubesWatched()`: the tubes from which this connection reserves
    /// jobs.
    fn list_tubes_watched(&self) -> Result<TubeList>;
    /// `release()`: gives a reserved job back, so that it can run again, with
    /// a new priority and after `delay` seconds. A worker does this when a
    /// job fails for a short time only.
    fn release(&self, job: &dyn JobIdInterface, priority: i64, delay: i64) -> Result<()>;
    /// `reserve()`: waits for a job of the watched tubes and reserves it for
    /// this connection.
    ///
    /// The wait ends with [`Error::Connection`](crate::Error::Connection)
    /// after the receive timeout of the socket, 10 seconds when the client
    /// has no other. Use
    /// [`reserve_with_timeout()`](Self::reserve_with_timeout) to wait for a
    /// given time.
    fn reserve(&self) -> Result<Job>;
    /// `bury()`: puts a reserved job aside, with a new priority. No worker
    /// gets it until it is kicked.
    fn bury(&self, job: &dyn JobIdInterface, priority: i64) -> Result<()>;
    /// `reserveJob()`: reserves one job by its id.
    fn reserve_job(&self, job: &dyn JobIdInterface) -> Result<Job>;
    /// `reserveWithTimeout()`: as [`reserve()`](Self::reserve), but waits
    /// `timeout` seconds; `None` when no job came. With 0, it does not wait.
    fn reserve_with_timeout(&self, timeout: i64) -> Result<Option<Job>>;
    /// `touch()`: gives a reserved job its full time again, for a worker that
    /// is still busy with it.
    fn touch(&self, job: &dyn JobIdInterface) -> Result<()>;
    /// `watch()`: also reserves jobs from this tube. Returns the number of
    /// tubes watched. A new connection watches `default`.
    fn watch(&self, tube: &TubeName) -> Result<i64>;
}
