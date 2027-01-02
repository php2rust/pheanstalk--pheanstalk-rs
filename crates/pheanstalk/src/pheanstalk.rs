//! The clients: `Pheanstalk` (all of it) and the three focused ones,
//! `PheanstalkManager`, `PheanstalkPublisher` and `PheanstalkSubscriber`.
//! They share one [`Connection`].
//!
//! Upstream: pda/pheanstalk src/Pheanstalk.php src/PheanstalkManager.php src/PheanstalkPublisher.php src/PheanstalkSubscriber.php src/StaticFactoryTrait.php

use crate::command::{
    BuryCommand, DeleteCommand, IgnoreCommand, KickCommand, KickJobCommand, ListTubeUsedCommand,
    ListTubesCommand, ListTubesWatchedCommand, PauseTubeCommand, PeekCommand, PeekJobCommand,
    PutCommand, ReleaseCommand, ReserveCommand, ReserveJobCommand, ReserveWithTimeoutCommand,
    StatsCommand, StatsJobCommand, StatsTubeCommand, TouchCommand, UseCommand, WatchCommand,
};
use crate::connection::{Connection, SharedConnection};
use crate::contract::{
    Interpret, PheanstalkClientInterface, PheanstalkManagerInterface, PheanstalkPublisherInterface,
    PheanstalkSubscriberInterface, SocketFactoryInterface,
};
use crate::exception::Result;
use crate::socket_factory::SocketFactory;
use crate::values::job::{Job, JobId, JobIdInterface, JobState, JobStats};
use crate::values::server_stats::ServerStats;
use crate::values::timeout::Timeout;
use crate::values::tube::{TubeList, TubeName, TubeStats};

/// Dispatch a command on the connection and interpret its response.
fn run<C: Interpret>(
    connection: &Connection,
    command: &C,
    timeout: Option<&Timeout>,
) -> Result<C::Output> {
    command.interpret(&connection.dispatch_command(command, timeout)?)
}

/// `StaticFactoryTrait`'s constructors, for every client.
macro_rules! static_factory {
    ($name:ident) => {
        impl $name {
            /// `create()`: a client over a [`SocketFactory`] that detects its
            /// implementation. It connects at the first command. Each timeout
            /// is 10 seconds when it is `None`.
            #[must_use]
            pub fn create(
                host: &str,
                port: u16,
                connect_timeout: Option<Timeout>,
                receive_timeout: Option<Timeout>,
            ) -> Self {
                Self::create_with_factory(Box::new(SocketFactory::new(
                    host,
                    port,
                    None,
                    connect_timeout,
                    receive_timeout,
                    None,
                )))
            }

            /// `createWithFactory()`: a client over the given socket
            /// factory.
            #[must_use]
            pub fn create_with_factory(factory: Box<dyn SocketFactoryInterface>) -> Self {
                Self::new(SharedConnection::new(Connection::new(factory)))
            }
        }
    };
}

/// `PheanstalkManager`: the management commands.
#[derive(Debug)]
pub struct PheanstalkManager {
    connection: SharedConnection,
}

impl PheanstalkManager {
    /// `new PheanstalkManager($connection)`.
    #[must_use]
    pub const fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    fn peek_state(&self, state: JobState) -> Result<Option<Job>> {
        run(&self.connection, &PeekCommand::new(state)?, None)
    }
}

static_factory!(PheanstalkManager);

impl PheanstalkClientInterface for PheanstalkManager {
    fn disconnect(&self) {
        self.connection.disconnect();
    }
}

impl PheanstalkManagerInterface for PheanstalkManager {
    fn kick(&self, max: i64) -> Result<i64> {
        run(&self.connection, &KickCommand::new(max), None)
    }

    fn kick_job(&self, job: &dyn JobIdInterface) -> Result<()> {
        run(&self.connection, &KickJobCommand::new(job), None).map(drop)
    }

    fn list_tubes(&self) -> Result<TubeList> {
        run(&self.connection, &ListTubesCommand, None)
    }

    fn pause_tube(&self, tube: &TubeName, delay: i64) -> Result<()> {
        run(&self.connection, &PauseTubeCommand::new(tube, delay), None).map(drop)
    }

    fn resume_tube(&self, tube: &TubeName) -> Result<()> {
        // Pausing a tube with zero delay resumes it.
        self.pause_tube(tube, 0)
    }

    fn peek(&self, job: &dyn JobIdInterface) -> Result<Job> {
        run(&self.connection, &PeekJobCommand::new(job), None)
    }

    fn peek_ready(&self) -> Result<Option<Job>> {
        self.peek_state(JobState::Ready)
    }

    fn peek_delayed(&self) -> Result<Option<Job>> {
        self.peek_state(JobState::Delayed)
    }

    fn peek_buried(&self) -> Result<Option<Job>> {
        self.peek_state(JobState::Buried)
    }

    fn stats_job(&self, job: &dyn JobIdInterface) -> Result<JobStats> {
        run(&self.connection, &StatsJobCommand::new(job), None)
    }

    fn stats_tube(&self, tube: &TubeName) -> Result<TubeStats> {
        run(&self.connection, &StatsTubeCommand::new(tube), None)
    }

    fn stats(&self) -> Result<ServerStats> {
        run(&self.connection, &StatsCommand, None)
    }
}

/// `PheanstalkPublisher`: the commands that put jobs.
#[derive(Debug)]
pub struct PheanstalkPublisher {
    connection: SharedConnection,
}

impl PheanstalkPublisher {
    /// `new PheanstalkPublisher($connection)`.
    #[must_use]
    pub const fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

static_factory!(PheanstalkPublisher);

impl PheanstalkClientInterface for PheanstalkPublisher {
    fn disconnect(&self) {
        self.connection.disconnect();
    }
}

impl PheanstalkPublisherInterface for PheanstalkPublisher {
    fn list_tube_used(&self) -> Result<TubeName> {
        run(&self.connection, &ListTubeUsedCommand, None)
    }

    fn put(&self, data: &[u8], priority: i64, delay: i64, time_to_release: i64) -> Result<JobId> {
        run(
            &self.connection,
            &PutCommand::new(data, priority, delay, time_to_release),
            None,
        )
    }

    fn use_tube(&self, tube: &TubeName) -> Result<()> {
        run(&self.connection, &UseCommand::new(tube), None).map(drop)
    }
}

/// `PheanstalkSubscriber`: the commands that take and handle jobs.
#[derive(Debug)]
pub struct PheanstalkSubscriber {
    connection: SharedConnection,
}

impl PheanstalkSubscriber {
    /// `new PheanstalkSubscriber($connection)`.
    #[must_use]
    pub const fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

static_factory!(PheanstalkSubscriber);

impl PheanstalkClientInterface for PheanstalkSubscriber {
    fn disconnect(&self) {
        self.connection.disconnect();
    }
}

impl PheanstalkSubscriberInterface for PheanstalkSubscriber {
    fn delete(&self, job: &dyn JobIdInterface) -> Result<()> {
        run(&self.connection, &DeleteCommand::new(job), None).map(drop)
    }

    fn ignore(&self, tube: &TubeName) -> Result<i64> {
        run(&self.connection, &IgnoreCommand::new(tube), None)
    }

    fn list_tubes_watched(&self) -> Result<TubeList> {
        run(&self.connection, &ListTubesWatchedCommand, None)
    }

    fn release(&self, job: &dyn JobIdInterface, priority: i64, delay: i64) -> Result<()> {
        run(
            &self.connection,
            &ReleaseCommand::new(job, priority, delay),
            None,
        )
        .map(drop)
    }

    fn reserve(&self) -> Result<Job> {
        run(&self.connection, &ReserveCommand, None)
    }

    fn bury(&self, job: &dyn JobIdInterface, priority: i64) -> Result<()> {
        run(&self.connection, &BuryCommand::new(job, priority), None).map(drop)
    }

    fn reserve_job(&self, job: &dyn JobIdInterface) -> Result<Job> {
        run(&self.connection, &ReserveJobCommand::new(job), None)
    }

    fn reserve_with_timeout(&self, timeout: i64) -> Result<Option<Job>> {
        // The read waits for the reservation timeout on top of the
        // socket's own.
        let wait = Timeout::new(timeout, 0)?;
        run(
            &self.connection,
            &ReserveWithTimeoutCommand::new(timeout),
            Some(&wait),
        )
    }

    fn touch(&self, job: &dyn JobIdInterface) -> Result<()> {
        run(&self.connection, &TouchCommand::new(job), None).map(drop)
    }

    fn watch(&self, tube: &TubeName) -> Result<i64> {
        run(&self.connection, &WatchCommand::new(tube), None)
    }
}

/// `Pheanstalk`: every command in one client. Upstream recommends the
/// focused clients for code that needs only some of them.
#[derive(Debug)]
pub struct Pheanstalk {
    manager: PheanstalkManager,
    publisher: PheanstalkPublisher,
    subscriber: PheanstalkSubscriber,
}

impl Pheanstalk {
    /// `new Pheanstalk($connection)`.
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self {
            manager: PheanstalkManager::new(SharedConnection::clone(&connection)),
            subscriber: PheanstalkSubscriber::new(SharedConnection::clone(&connection)),
            publisher: PheanstalkPublisher::new(connection),
        }
    }
}

static_factory!(Pheanstalk);

impl PheanstalkClientInterface for Pheanstalk {
    fn disconnect(&self) {
        self.manager.disconnect();
    }
}

impl PheanstalkManagerInterface for Pheanstalk {
    fn kick(&self, max: i64) -> Result<i64> {
        self.manager.kick(max)
    }

    fn kick_job(&self, job: &dyn JobIdInterface) -> Result<()> {
        self.manager.kick_job(job)
    }

    fn list_tubes(&self) -> Result<TubeList> {
        self.manager.list_tubes()
    }

    fn pause_tube(&self, tube: &TubeName, delay: i64) -> Result<()> {
        self.manager.pause_tube(tube, delay)
    }

    fn resume_tube(&self, tube: &TubeName) -> Result<()> {
        self.manager.resume_tube(tube)
    }

    fn peek(&self, job: &dyn JobIdInterface) -> Result<Job> {
        self.manager.peek(job)
    }

    fn peek_ready(&self) -> Result<Option<Job>> {
        self.manager.peek_ready()
    }

    fn peek_delayed(&self) -> Result<Option<Job>> {
        self.manager.peek_delayed()
    }

    fn peek_buried(&self) -> Result<Option<Job>> {
        self.manager.peek_buried()
    }

    fn stats_job(&self, job: &dyn JobIdInterface) -> Result<JobStats> {
        self.manager.stats_job(job)
    }

    fn stats_tube(&self, tube: &TubeName) -> Result<TubeStats> {
        self.manager.stats_tube(tube)
    }

    fn stats(&self) -> Result<ServerStats> {
        self.manager.stats()
    }
}

impl PheanstalkPublisherInterface for Pheanstalk {
    fn list_tube_used(&self) -> Result<TubeName> {
        self.publisher.list_tube_used()
    }

    fn put(&self, data: &[u8], priority: i64, delay: i64, time_to_release: i64) -> Result<JobId> {
        self.publisher.put(data, priority, delay, time_to_release)
    }

    fn use_tube(&self, tube: &TubeName) -> Result<()> {
        self.publisher.use_tube(tube)
    }
}

impl PheanstalkSubscriberInterface for Pheanstalk {
    fn delete(&self, job: &dyn JobIdInterface) -> Result<()> {
        self.subscriber.delete(job)
    }

    fn ignore(&self, tube: &TubeName) -> Result<i64> {
        self.subscriber.ignore(tube)
    }

    fn list_tubes_watched(&self) -> Result<TubeList> {
        self.subscriber.list_tubes_watched()
    }

    fn release(&self, job: &dyn JobIdInterface, priority: i64, delay: i64) -> Result<()> {
        self.subscriber.release(job, priority, delay)
    }

    fn reserve(&self) -> Result<Job> {
        self.subscriber.reserve()
    }

    fn bury(&self, job: &dyn JobIdInterface, priority: i64) -> Result<()> {
        self.subscriber.bury(job, priority)
    }

    fn reserve_job(&self, job: &dyn JobIdInterface) -> Result<Job> {
        self.subscriber.reserve_job(job)
    }

    fn reserve_with_timeout(&self, timeout: i64) -> Result<Option<Job>> {
        self.subscriber.reserve_with_timeout(timeout)
    }

    fn touch(&self, job: &dyn JobIdInterface) -> Result<()> {
        self.subscriber.touch(job)
    }

    fn watch(&self, tube: &TubeName) -> Result<i64> {
        self.subscriber.watch(tube)
    }
}
