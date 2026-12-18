//! The commands about one job.
//!
//! Upstream: pda/pheanstalk src/Command/BuryCommand.php src/Command/DeleteCommand.php src/Command/KickJobCommand.php src/Command/PeekJobCommand.php src/Command/ReleaseCommand.php src/Command/ReserveJobCommand.php src/Command/StatsJobCommand.php src/Command/TouchCommand.php

use super::JobCommand;
use crate::contract::{CommandInterface, Interpret};
use crate::exception::{Error, Result, malformed};
use crate::parser::YamlDictionaryParser;
use crate::values::job::{Job, JobCommandTemplate, JobId, JobIdInterface, JobStats};
use crate::values::response::{RawResponse, ResponseType, Success};

/// `new Job(new JobId($response->argument), $response->data)` when the
/// response has both.
pub(super) fn job_of(response: &RawResponse) -> Result<Option<Job>> {
    match (&response.argument, &response.data) {
        (Some(argument), Some(data)) => {
            let id = JobId::new(argument.to_php_string().as_str())?;
            Ok(Some(Job::new(&id, data.clone())))
        }
        _ => Ok(None),
    }
}

macro_rules! job_command {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            job_id: JobId,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($jobId)`.")]
            #[must_use]
            pub fn new(job_id: &dyn JobIdInterface) -> Self {
                Self { job_id: JobId::of(job_id) }
            }
        }

        impl CommandInterface for $name {
            fn get_command_line(&self) -> String {
                self.job_command_line()
            }
        }
    };
}

/// `BuryCommand`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuryCommand {
    job_id: JobId,
    priority: i64,
}

impl BuryCommand {
    /// `new BuryCommand($jobId, $priority)`.
    #[must_use]
    pub fn new(job_id: &dyn JobIdInterface, priority: i64) -> Self {
        Self {
            job_id: JobId::of(job_id),
            priority,
        }
    }
}

impl CommandInterface for BuryCommand {
    fn get_command_line(&self) -> String {
        self.job_command_line()
    }
}

impl JobCommand for BuryCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known(format!("bury {{id}} {}", self.priority))
    }
}

impl Interpret for BuryCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::JobNotFound),
            ResponseType::Buried => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `DeleteCommand`.
    DeleteCommand
);

impl JobCommand for DeleteCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("delete {id}".to_owned())
    }
}

impl Interpret for DeleteCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::JobNotFound),
            ResponseType::Deleted => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `KickJobCommand`.
    KickJobCommand
);

impl JobCommand for KickJobCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("kick-job {id}".to_owned())
    }
}

impl Interpret for KickJobCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::JobNotFound),
            ResponseType::Kicked => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `PeekJobCommand`.
    PeekJobCommand
);

impl JobCommand for PeekJobCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("peek {id}".to_owned())
    }
}

impl Interpret for PeekJobCommand {
    type Output = Job;

    fn interpret(&self, response: &RawResponse) -> Result<Job> {
        if response.response_type == ResponseType::Found
            && let Some(job) = job_of(response)?
        {
            return Ok(job);
        }
        Err(match response.response_type {
            ResponseType::NotFound => Error::JobNotFound,
            ResponseType::Found => malformed::EXPECTED_DATA_AND_INTEGER_ARGUMENT,
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}

/// `ReleaseCommand`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseCommand {
    job_id: JobId,
    priority: i64,
    delay: i64,
}

impl ReleaseCommand {
    /// `new ReleaseCommand($job, $priority, $delay)`.
    #[must_use]
    pub fn new(job_id: &dyn JobIdInterface, priority: i64, delay: i64) -> Self {
        Self {
            job_id: JobId::of(job_id),
            priority,
            delay,
        }
    }
}

impl CommandInterface for ReleaseCommand {
    fn get_command_line(&self) -> String {
        self.job_command_line()
    }
}

impl JobCommand for ReleaseCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known(format!("release {{id}} {} {}", self.priority, self.delay))
    }
}

impl Interpret for ReleaseCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::JobNotFound),
            ResponseType::Released => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `ReserveJobCommand`.
    ReserveJobCommand
);

impl JobCommand for ReserveJobCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("reserve-job {id}".to_owned())
    }
}

impl Interpret for ReserveJobCommand {
    type Output = Job;

    fn interpret(&self, response: &RawResponse) -> Result<Job> {
        match response.response_type {
            ResponseType::Reserved => {
                job_of(response)?.ok_or(malformed::EXPECTED_DATA_AND_INTEGER_ARGUMENT)
            }
            ResponseType::NotFound => Err(Error::JobNotFound),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `StatsJobCommand`.
    StatsJobCommand
);

impl JobCommand for StatsJobCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("stats-job {id}".to_owned())
    }
}

impl Interpret for StatsJobCommand {
    type Output = JobStats;

    fn interpret(&self, response: &RawResponse) -> Result<JobStats> {
        match (response.response_type, &response.data) {
            (ResponseType::Ok, Some(data)) => {
                JobStats::from_beanstalk_array(&YamlDictionaryParser::parse(data))
            }
            (ResponseType::NotFound, _) => Err(Error::JobNotFound),
            (ResponseType::Ok, None) => Err(malformed::EXPECTED_DATA),
            (other, _) => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

job_command!(
    /// `TouchCommand`.
    TouchCommand
);

impl JobCommand for TouchCommand {
    fn job_id(&self) -> &JobId {
        &self.job_id
    }

    fn get_command_template(&self) -> JobCommandTemplate {
        JobCommandTemplate::known("touch {id}".to_owned())
    }
}

impl Interpret for TouchCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::JobNotFound),
            ResponseType::Touched => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}
