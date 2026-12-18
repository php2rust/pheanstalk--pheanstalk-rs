//! beanstalkd's commands: each builds its command line and interprets
//! the raw response.
//!
//! The abstract `JobCommand` and `TubeCommand` are the traits
//! [`JobCommand`] and [`TubeCommand`]: a command gives its id or tube and
//! its template, and the trait renders the command line.
//!
//! Upstream: pda/pheanstalk src/Command/JobCommand.php src/Command/TubeCommand.php

mod job;
mod other;
mod tube;

pub use job::{
    BuryCommand, DeleteCommand, KickJobCommand, PeekJobCommand, ReleaseCommand, ReserveJobCommand,
    StatsJobCommand, TouchCommand,
};
pub use other::{
    KickCommand, ListTubeUsedCommand, ListTubesCommand, ListTubesWatchedCommand, PeekCommand,
    PutCommand, ReserveCommand, ReserveWithTimeoutCommand, StatsCommand,
};
pub use tube::{IgnoreCommand, PauseTubeCommand, StatsTubeCommand, UseCommand, WatchCommand};

use crate::values::job::{JobCommandTemplate, JobId};
use crate::values::tube::{TubeCommandTemplate, TubeName};

/// `JobCommand`: a command about one job.
pub trait JobCommand {
    /// The job the command is about.
    fn job_id(&self) -> &JobId;

    /// `getCommandTemplate()`.
    fn get_command_template(&self) -> JobCommandTemplate;

    /// `getCommandLine()`: the template with the job's id.
    fn job_command_line(&self) -> String {
        self.get_command_template().render(self.job_id())
    }
}

/// `TubeCommand`: a command about one tube.
pub trait TubeCommand {
    /// The tube the command is about (`$tube`).
    fn tube(&self) -> &TubeName;

    /// `getCommandTemplate()`.
    fn get_command_template(&self) -> TubeCommandTemplate;

    /// `getCommandLine()`: the template with the tube's name.
    fn tube_command_line(&self) -> String {
        self.get_command_template().render(self.tube())
    }
}
