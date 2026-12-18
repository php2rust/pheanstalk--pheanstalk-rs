//! The commands about the server, the tubes in use and new jobs.
//!
//! Upstream: pda/pheanstalk src/Command/KickCommand.php src/Command/ListTubeUsedCommand.php src/Command/ListTubesCommand.php src/Command/ListTubesWatchedCommand.php src/Command/PeekCommand.php src/Command/PutCommand.php src/Command/ReserveCommand.php src/Command/ReserveWithTimeoutCommand.php src/Command/StatsCommand.php

use super::job::job_of;
use crate::contract::{CommandInterface, Interpret};
use crate::exception::{Error, Result, malformed};
use crate::parser::{YamlDictionaryParser, YamlListParser};
use crate::values::job::{Job, JobId, JobState};
use crate::values::response::{Argument, RawResponse, ResponseType};
use crate::values::server_stats::ServerStats;
use crate::values::tube::{TubeList, TubeName};

/// `KickCommand`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KickCommand {
    max: i64,
}

impl KickCommand {
    /// `new KickCommand($max)`.
    #[must_use]
    pub const fn new(max: i64) -> Self {
        Self { max }
    }
}

impl CommandInterface for KickCommand {
    fn get_command_line(&self) -> String {
        format!("kick {}", self.max)
    }
}

impl Interpret for KickCommand {
    type Output = i64;

    fn interpret(&self, response: &RawResponse) -> Result<i64> {
        if response.response_type == ResponseType::Kicked
            && let Some(count) = response.int_argument()
        {
            return Ok(count);
        }
        Err(match response.response_type {
            ResponseType::Kicked => malformed::EXPECTED_INTEGER_ARGUMENT,
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}

/// `ListTubeUsedCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListTubeUsedCommand;

impl CommandInterface for ListTubeUsedCommand {
    fn get_command_line(&self) -> String {
        "list-tube-used".to_owned()
    }
}

impl Interpret for ListTubeUsedCommand {
    type Output = TubeName;

    fn interpret(&self, response: &RawResponse) -> Result<TubeName> {
        match (response.response_type, &response.argument) {
            // `new TubeName($argument)` takes the int of a numeric name.
            (ResponseType::Using, Some(Argument::Int(name))) => TubeName::from_int(*name),
            (ResponseType::Using, Some(Argument::String(name))) => TubeName::new(name),
            (ResponseType::Using, None) => Err(malformed::EXPECTED_STRING_ARGUMENT),
            (other, _) => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

/// The tube list of a `list-tubes` or `list-tubes-watched` response.
fn tube_list(response: &RawResponse) -> Result<TubeList> {
    match (response.response_type, &response.data) {
        (ResponseType::Ok, Some(data)) => {
            let names = YamlListParser::parse(data);
            Ok(TubeList::new(
                names
                    .iter()
                    .map(|name| TubeName::new(name))
                    .collect::<Result<_>>()?,
            ))
        }
        (ResponseType::Ok, None) => Err(malformed::EXPECTED_DATA),
        (other, _) => Err(Error::UnsupportedResponse(Some(other))),
    }
}

/// `ListTubesCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListTubesCommand;

impl CommandInterface for ListTubesCommand {
    fn get_command_line(&self) -> String {
        "list-tubes".to_owned()
    }
}

impl Interpret for ListTubesCommand {
    type Output = TubeList;

    fn interpret(&self, response: &RawResponse) -> Result<TubeList> {
        tube_list(response)
    }
}

/// `ListTubesWatchedCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListTubesWatchedCommand;

impl CommandInterface for ListTubesWatchedCommand {
    fn get_command_line(&self) -> String {
        "list-tubes-watched".to_owned()
    }
}

impl Interpret for ListTubesWatchedCommand {
    type Output = TubeList;

    fn interpret(&self, response: &RawResponse) -> Result<TubeList> {
        tube_list(response)
    }
}

/// `PeekCommand`: peek at the next job in a state. `NOT_FOUND` is
/// `Success` upstream, `None` here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeekCommand {
    command: &'static str,
}

impl PeekCommand {
    /// `new PeekCommand($state)`: `RESERVED` is an
    /// `\InvalidArgumentException`.
    pub fn new(state: JobState) -> Result<Self> {
        let command = match state {
            JobState::Buried => "peek-buried",
            JobState::Delayed => "peek-delayed",
            JobState::Ready => "peek-ready",
            JobState::Reserved => {
                return Err(Error::InvalidArgument(
                    "Peeking at reserved jobs is not supported".to_owned(),
                ));
            }
        };
        Ok(Self { command })
    }
}

impl CommandInterface for PeekCommand {
    fn get_command_line(&self) -> String {
        self.command.to_owned()
    }
}

impl Interpret for PeekCommand {
    type Output = Option<Job>;

    fn interpret(&self, response: &RawResponse) -> Result<Option<Job>> {
        if response.response_type == ResponseType::Found
            && let Some(job) = job_of(response)?
        {
            return Ok(Some(job));
        }
        match response.response_type {
            ResponseType::NotFound => Ok(None),
            ResponseType::Found => Err(malformed::EXPECTED_DATA_AND_INTEGER_ARGUMENT),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

/// `PutCommand`: a new job with its data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutCommand {
    data: Vec<u8>,
    priority: i64,
    delay: i64,
    ttr: i64,
}

impl PutCommand {
    /// `new PutCommand($data, $priority, $delay, $ttr)`.
    #[must_use]
    pub fn new(data: impl Into<Vec<u8>>, priority: i64, delay: i64, ttr: i64) -> Self {
        Self {
            data: data.into(),
            priority,
            delay,
            ttr,
        }
    }
}

impl CommandInterface for PutCommand {
    fn get_command_line(&self) -> String {
        format!(
            "put {} {} {} {}",
            self.priority,
            self.delay,
            self.ttr,
            self.data.len()
        )
    }

    fn get_data(&self) -> Option<&[u8]> {
        Some(&self.data)
    }
}

impl Interpret for PutCommand {
    type Output = JobId;

    fn interpret(&self, response: &RawResponse) -> Result<JobId> {
        match (response.response_type, &response.argument) {
            (ResponseType::Inserted, Some(argument)) => {
                JobId::new(argument.to_php_string().as_str())
            }
            (ResponseType::Buried, Some(argument)) => Err(Error::JobBuried(JobId::new(
                argument.to_php_string().as_str(),
            )?)),
            (ResponseType::Buried, None) => Err(malformed::EXPECTED_INTEGER_ARGUMENT),
            (ResponseType::ExpectedCrlf, _) => Err(Error::ExpectedCrlf),
            (ResponseType::Draining, _) => Err(Error::ServerDraining),
            (ResponseType::JobTooBig, _) => Err(Error::JobTooBig),
            (ResponseType::Inserted, None) => Err(malformed::EXPECTED_DATA),
            (other, _) => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

/// `ReserveCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReserveCommand;

impl CommandInterface for ReserveCommand {
    fn get_command_line(&self) -> String {
        "reserve".to_owned()
    }
}

impl Interpret for ReserveCommand {
    type Output = Job;

    fn interpret(&self, response: &RawResponse) -> Result<Job> {
        match response.response_type {
            ResponseType::Reserved => {
                job_of(response)?.ok_or(malformed::EXPECTED_DATA_AND_INTEGER_ARGUMENT)
            }
            ResponseType::DeadlineSoon => Err(Error::DeadlineSoon),
            ResponseType::TimedOut => Err(Error::TimedOut),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

/// `ReserveWithTimeoutCommand`: `TIMED_OUT` is `Success` upstream, `None`
/// here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReserveWithTimeoutCommand {
    timeout: i64,
}

impl ReserveWithTimeoutCommand {
    /// `new ReserveWithTimeoutCommand($timeout)`.
    #[must_use]
    pub const fn new(timeout: i64) -> Self {
        Self { timeout }
    }
}

impl CommandInterface for ReserveWithTimeoutCommand {
    fn get_command_line(&self) -> String {
        format!("reserve-with-timeout {}", self.timeout)
    }
}

impl Interpret for ReserveWithTimeoutCommand {
    type Output = Option<Job>;

    fn interpret(&self, response: &RawResponse) -> Result<Option<Job>> {
        match response.response_type {
            ResponseType::Reserved => job_of(response)?
                .map(Some)
                .ok_or(malformed::EXPECTED_DATA_AND_INTEGER_ARGUMENT),
            ResponseType::TimedOut => Ok(None),
            ResponseType::DeadlineSoon => Err(Error::DeadlineSoon),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

/// `StatsCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatsCommand;

impl CommandInterface for StatsCommand {
    fn get_command_line(&self) -> String {
        "stats".to_owned()
    }
}

impl Interpret for StatsCommand {
    type Output = ServerStats;

    fn interpret(&self, response: &RawResponse) -> Result<ServerStats> {
        match (response.response_type, &response.data) {
            (ResponseType::Ok, Some(data)) => {
                ServerStats::from_beanstalk_array(&YamlDictionaryParser::parse(data))
            }
            (ResponseType::Ok, None) => Err(malformed::EXPECTED_DATA),
            (other, _) => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}
