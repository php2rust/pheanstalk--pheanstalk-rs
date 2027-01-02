//! A Rust port of [pda/pheanstalk](https://github.com/pheanstalk/pheanstalk),
//! the PHP client of the [beanstalkd](https://beanstalkd.github.io/) work
//! queue.
//!
//! A producer puts jobs into a tube, and a worker reserves them:
//!
//! ```no_run
//! use php2rs_pheanstalk_pheanstalk::{
//!     DEFAULT_DELAY, DEFAULT_PORT, DEFAULT_PRIORITY, DEFAULT_TTR, Error, Pheanstalk,
//!     PheanstalkPublisherInterface, PheanstalkSubscriberInterface, TubeName,
//! };
//!
//! # fn main() -> Result<(), Error> {
//! let tube = TubeName::new("mails")?;
//! let client = Pheanstalk::create("127.0.0.1", DEFAULT_PORT, None, None);
//!
//! client.use_tube(&tube)?;
//! client.put(b"a job", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)?;
//!
//! client.watch(&tube)?;
//! if let Some(job) = client.reserve_with_timeout(5)? {
//!     println!("{}", String::from_utf8_lossy(job.get_data()));
//!     client.delete(&job)?;
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Where to start
//!
//! - [`Pheanstalk`] has all the commands. [`PheanstalkPublisher`],
//!   [`PheanstalkSubscriber`] and [`PheanstalkManager`] each have a part of
//!   them. The commands are methods of the `*Interface` traits: import the
//!   traits that you use.
//! - [`Error`] is one enum for the exceptions of the PHP package.
//! - [`SocketFactory`] selects the socket and the timeouts.
//! - Threads can share a client, but a `reserve` that waits stops the other
//!   threads that use the same connection. Use one client for each worker.
//!
//! The names are those of the PHP package, in Rust's spelling:
//! `useTube()` is `use_tube()`. The [list of differences from PHP][differences]
//! is in the repository.
//!
//! [differences]: https://github.com/php2rust/pheanstalk--pheanstalk-rs/blob/main/crates/pheanstalk/docs/differences.md
//!
//! Upstream: none

pub mod command;
pub mod connection;
pub mod contract;
pub mod exception;
pub mod parser;
pub mod pheanstalk;
pub mod socket;
pub mod socket_factory;
pub mod values;

pub use connection::Connection;
pub use contract::{
    DEFAULT_DELAY, DEFAULT_PORT, DEFAULT_PRIORITY, DEFAULT_TTR, PheanstalkClientInterface,
    PheanstalkManagerInterface, PheanstalkPublisherInterface, PheanstalkSubscriberInterface,
};
pub use exception::{Error, Result};
pub use pheanstalk::{Pheanstalk, PheanstalkManager, PheanstalkPublisher, PheanstalkSubscriber};
pub use socket_factory::SocketFactory;
pub use values::SocketImplementation;
pub use values::job::{Job, JobId, JobIdInterface, JobState, JobStats};
pub use values::server_stats::ServerStats;
pub use values::timeout::Timeout;
pub use values::tube::{TubeList, TubeName, TubeStats};
