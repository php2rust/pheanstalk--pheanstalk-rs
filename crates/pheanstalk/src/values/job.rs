//! Jobs: their id, their data, their state, their stats and the command
//! template that names one.
//!
//! Upstream: pda/pheanstalk src/Contract/JobIdInterface.php src/Values/JobId.php src/Values/Job.php src/Values/JobState.php src/Values/JobStats.php src/Values/JobCommandTemplate.php

use crate::exception::{Error, Result};
use crate::parser::{Dictionary, YamlValue, is_digits};
use crate::values::tube::TubeName;

/// `JobIdInterface`: anything that names a job.
pub trait JobIdInterface {
    /// `getId()`: the id, a string of digits.
    fn get_id(&self) -> &str;
}

/// The `int|string|JobIdInterface` argument of `new JobId()`.
pub enum JobIdValue<'a> {
    /// An integer.
    Int(i64),
    /// A string.
    Str(&'a str),
    /// Another job id.
    Id(&'a dyn JobIdInterface),
}

impl From<i64> for JobIdValue<'_> {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl<'a> From<&'a str> for JobIdValue<'a> {
    fn from(value: &'a str) -> Self {
        Self::Str(value)
    }
}

impl<'a, T: JobIdInterface> From<&'a T> for JobIdValue<'a> {
    fn from(value: &'a T) -> Self {
        Self::Id(value)
    }
}

/// `JobId`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct JobId {
    id: String,
}

impl JobId {
    /// `new JobId($id)`: a string of digits, an integer >= 0 or another
    /// id.
    pub fn new<'a>(id: impl Into<JobIdValue<'a>>) -> Result<Self> {
        match id.into() {
            JobIdValue::Id(other) => Ok(Self {
                id: other.get_id().to_owned(),
            }),
            JobIdValue::Str(id) if is_digits(id) => Ok(Self { id: id.to_owned() }),
            JobIdValue::Int(id) if id >= 0 => Ok(Self { id: id.to_string() }),
            _ => Err(Error::InvalidArgument(
                "Id must a numeric string or an integer with value >= 0".to_owned(),
            )),
        }
    }

    /// `new JobId($other)`: the id of another job id.
    #[must_use]
    pub fn of(other: &dyn JobIdInterface) -> Self {
        Self {
            id: other.get_id().to_owned(),
        }
    }
}

impl JobIdInterface for JobId {
    fn get_id(&self) -> &str {
        &self.id
    }
}

/// `Job`: an id and its data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    id: JobId,
    data: Vec<u8>,
}

impl Job {
    /// `new Job($id, $data)`.
    #[must_use]
    pub fn new(id: &dyn JobIdInterface, data: impl Into<Vec<u8>>) -> Self {
        Self {
            id: JobId::of(id),
            data: data.into(),
        }
    }

    /// `getData()`.
    #[must_use]
    pub fn get_data(&self) -> &[u8] {
        &self.data
    }
}

impl JobIdInterface for Job {
    fn get_id(&self) -> &str {
        self.id.get_id()
    }
}

/// The `JobState` enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JobState {
    /// `delayed`: waits for its delay to end.
    Delayed,
    /// `ready`: a worker can reserve it.
    Ready,
    /// `buried`: put aside until it is kicked.
    Buried,
    /// `reserved`: a worker has it.
    Reserved,
}

impl JobState {
    /// The backing value.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Delayed => "delayed",
            Self::Ready => "ready",
            Self::Buried => "buried",
            Self::Reserved => "reserved",
        }
    }

    /// The case name (`->name`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Delayed => "DELAYED",
            Self::Ready => "READY",
            Self::Buried => "BURIED",
            Self::Reserved => "RESERVED",
        }
    }

    /// `JobState::tryFrom()`.
    #[must_use]
    pub fn try_from_value(value: &str) -> Option<Self> {
        [Self::Delayed, Self::Ready, Self::Buried, Self::Reserved]
            .into_iter()
            .find(|state| state.value() == value)
    }
}

/// `JobStats`: the answer of `stats-job`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "a field without a comment has a clear name, that of upstream's property"
)]
pub struct JobStats {
    pub id: JobId,
    pub tube: TubeName,
    pub state: JobState,
    /// `pri`: 0 is the most urgent.
    pub priority: i64,
    /// Seconds since the job was put.
    pub age: i64,
    /// Seconds before the job goes into the ready queue.
    pub delay: i64,
    /// `ttr`: the seconds a worker has for the job.
    pub time_to_release: i64,
    /// Seconds until the server makes the job ready. Only for a reserved or
    /// delayed job.
    pub time_left: i64,
    /// The number of the oldest binlog file that has the job; 0 without a
    /// binlog.
    pub file: i64,
    pub reserves: i64,
    /// How many times a worker did not finish the job in time.
    pub timeouts: i64,
    pub releases: i64,
    pub buries: i64,
    pub kicks: i64,
}

/// `JobStats::KEYS`.
const JOB_STATS_KEYS: [&str; 14] = [
    "id",
    "tube",
    "state",
    "pri",
    "age",
    "delay",
    "ttr",
    "time-left",
    "file",
    "reserves",
    "timeouts",
    "releases",
    "buries",
    "kicks",
];

impl JobStats {
    /// `JobStats::fromBeanstalkArray()`.
    pub fn from_beanstalk_array(data: &Dictionary) -> Result<Self> {
        // Check that all expected keys are there.
        for key in JOB_STATS_KEYS {
            if data.get(key).is_none() {
                return Err(Error::InvalidArgument(format!(
                    "Data array is missing expected key {key}"
                )));
            }
        }
        let get = |key: &str| data.get(key).cloned().unwrap_or(YamlValue::Int(0));
        let tube = match get("tube") {
            YamlValue::String(tube) => TubeName::new(&tube)?,
            YamlValue::Int(tube) => TubeName::from_int(tube)?,
            other => {
                return Err(type_error(
                    "Pheanstalk\\Values\\TubeName::__construct()",
                    1,
                    "value",
                    "string|int",
                    &other,
                ));
            }
        };
        let state = match get("state") {
            YamlValue::String(state) => JobState::try_from_value(&state),
            _ => None,
        }
        .ok_or_else(|| Error::InvalidArgument("Invalid value given for state".to_owned()))?;
        let id = match get("id") {
            YamlValue::String(id) => JobId::new(id.as_str())?,
            YamlValue::Int(id) => JobId::new(id)?,
            other => {
                return Err(type_error(
                    "Pheanstalk\\Values\\JobId::__construct()",
                    1,
                    "id",
                    "JobIdInterface|string|int",
                    &other,
                ));
            }
        };
        // WSL2/Beanstalkd compatibility: cast int fields to ensure strict
        // typing (handles float drift like -1.0 → -1).
        let int = |key: &str| get(key).to_int();
        Ok(Self {
            id,
            tube,
            state,
            priority: int("pri"),
            age: int("age"),
            delay: int("delay"),
            time_to_release: int("ttr"),
            time_left: int("time-left"),
            file: int("file"),
            reserves: int("reserves"),
            timeouts: int("timeouts"),
            releases: int("releases"),
            buries: int("buries"),
            kicks: int("kicks"),
        })
    }
}

/// PHP's `\TypeError` for an argument of the wrong type.
pub(crate) fn type_error(
    function: &str,
    position: usize,
    name: &str,
    expected: &str,
    given: &YamlValue,
) -> Error {
    Error::Type(format!(
        "{function}: Argument #{position} (${name}) must be of type {expected}, {} given",
        given.debug_type()
    ))
}

/// `JobCommandTemplate`: a command line with an `{id}` placeholder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobCommandTemplate {
    value: String,
}

impl JobCommandTemplate {
    const PLACEHOLDER: &'static str = "{id}";

    /// `new JobCommandTemplate($value)`.
    pub fn new(value: &str) -> Result<Self> {
        if !value.contains(Self::PLACEHOLDER) {
            return Err(Error::InvalidArgument(
                "Job command template must contain job id placeholder".to_owned(),
            ));
        }
        Ok(Self {
            value: value.to_owned(),
        })
    }

    /// `render()`: the template with the job's id.
    #[must_use]
    pub fn render(&self, job_id: &dyn JobIdInterface) -> String {
        self.value.replace(Self::PLACEHOLDER, job_id.get_id())
    }

    /// The template of a command of this crate, whose text has the
    /// placeholder.
    pub(crate) fn known(value: String) -> Self {
        debug_assert!(
            value.contains(Self::PLACEHOLDER),
            "a command template names {{id}}"
        );
        Self { value }
    }
}
