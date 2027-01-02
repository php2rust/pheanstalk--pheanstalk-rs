//! Tubes: their name, a list of names, their stats and the command
//! template that names one.
//!
//! Upstream: pda/pheanstalk src/Values/TubeName.php src/Values/TubeList.php src/Values/TubeStats.php src/Values/TubeCommandTemplate.php

use std::{fmt, slice, vec};

use crate::exception::{Error, Result};
use crate::parser::{Dictionary, YamlValue};
use crate::values::job::type_error;

/// `TubeName`: at most 200 bytes of `[A-Za-z0-9\-+/;.$_()]`, not
/// starting with `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TubeName {
    value: String,
}

impl TubeName {
    /// `new TubeName($value)` for a string.
    pub fn new(value: &str) -> Result<Self> {
        if value.len() > 200 {
            return Err(Error::InvalidArgument(
                "Tube name must not exceed 200 bytes".to_owned(),
            ));
        }
        if !Self::matches_format(value) {
            return Err(Error::InvalidArgument(
                "Invalid tube name format".to_owned(),
            ));
        }
        Ok(Self {
            value: value.to_owned(),
        })
    }

    /// `new TubeName($value)` for an integer.
    pub fn from_int(value: i64) -> Result<Self> {
        Self::new(&value.to_string())
    }

    /// `TubeName::default()`: `default`.
    #[must_use]
    pub fn default_tube() -> Self {
        Self {
            value: "default".to_owned(),
        }
    }

    /// `$value`.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// `~^[A-Za-z0-9+/;.$_()][A-Za-z0-9\-+/;.$_()]*$~`; PCRE's `$` also
    /// matches before a final "\n".
    fn matches_format(value: &str) -> bool {
        let name = value.strip_suffix('\n').unwrap_or(value);
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"+/;.$_()".contains(&byte);
        let mut bytes = name.bytes();
        bytes.next().is_some_and(allowed) && bytes.all(|byte| byte == b'-' || allowed(byte))
    }
}

impl fmt::Display for TubeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

/// `TubeList`: tube names, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TubeList {
    tubes: Vec<TubeName>,
}

impl TubeList {
    /// `new TubeList(...$tubes)`.
    #[must_use]
    pub const fn new(tubes: Vec<TubeName>) -> Self {
        Self { tubes }
    }

    /// `iterator_to_array($list)`.
    #[must_use]
    pub fn to_vec(&self) -> Vec<TubeName> {
        self.tubes.clone()
    }

    /// `getIterator()`.
    pub fn iter(&self) -> slice::Iter<'_, TubeName> {
        self.tubes.iter()
    }
}

impl IntoIterator for TubeList {
    type Item = TubeName;
    type IntoIter = vec::IntoIter<TubeName>;

    fn into_iter(self) -> Self::IntoIter {
        self.tubes.into_iter()
    }
}

impl<'a> IntoIterator for &'a TubeList {
    type Item = &'a TubeName;
    type IntoIter = slice::Iter<'a, TubeName>;

    fn into_iter(self) -> Self::IntoIter {
        self.tubes.iter()
    }
}

/// `TubeStats`: the answer of `stats-tube`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "a field without a comment has a clear name, that of upstream's property"
)]
pub struct TubeStats {
    pub name: TubeName,
    /// Ready jobs with a priority below 1024.
    pub current_jobs_urgent: i64,
    pub current_jobs_ready: i64,
    pub current_jobs_reserved: i64,
    pub current_jobs_delayed: i64,
    pub current_jobs_buried: i64,
    /// Jobs created since the server started.
    pub total_jobs: i64,
    /// Connections that put jobs into this tube.
    pub current_using: i64,
    /// Connections that wait for a job in a `reserve` command.
    pub current_waiting: i64,
    /// Connections that reserve jobs from this tube.
    pub current_watching: i64,
    /// The length of the pause, in seconds.
    pub pause: i64,
    pub cmd_delete: i64,
    pub cmd_pause_tube: i64,
    /// Seconds until the pause ends.
    pub pause_time_left: i64,
}

/// `TubeStats::KEYS`, with the constructor's parameter names.
const TUBE_STATS_KEYS: [(&str, &str); 14] = [
    ("name", "name"),
    ("current-jobs-urgent", "currentJobsUrgent"),
    ("current-jobs-ready", "currentJobsReady"),
    ("current-jobs-reserved", "currentJobsReserved"),
    ("current-jobs-delayed", "currentJobsDelayed"),
    ("current-jobs-buried", "currentJobsBuried"),
    ("total-jobs", "totalJobs"),
    ("current-using", "currentUsing"),
    ("current-waiting", "currentWaiting"),
    ("current-watching", "currentWatching"),
    ("pause", "pause"),
    ("cmd-delete", "cmdDelete"),
    ("cmd-pause-tube", "cmdPauseTube"),
    ("pause-time-left", "pauseTimeLeft"),
];

impl TubeStats {
    /// `TubeStats::fromBeanstalkArray()`. The integers are passed under
    /// `strict_types`: another type is PHP's `\TypeError`.
    pub fn from_beanstalk_array(data: &Dictionary) -> Result<Self> {
        // Check that all expected keys are there.
        for (key, _) in TUBE_STATS_KEYS {
            if data.get(key).is_none() {
                return Err(Error::InvalidArgument(format!(
                    "Data array is missing expected key {key}"
                )));
            }
        }
        let name = match data.get("name") {
            Some(YamlValue::String(name)) => Self::tube_name(name)?,
            Some(YamlValue::Int(name)) => TubeName::from_int(*name)?,
            Some(other) => {
                return Err(type_error(
                    "Pheanstalk\\Values\\TubeName::__construct()",
                    1,
                    "value",
                    "string|int",
                    other,
                ));
            }
            None => TubeName::default_tube(),
        };
        let mut values = [0_i64; 13];
        for (index, (key, parameter)) in TUBE_STATS_KEYS.iter().enumerate().skip(1) {
            match data.get(key) {
                Some(YamlValue::Int(value)) => values[index - 1] = *value,
                Some(other) => {
                    return Err(type_error(
                        "Pheanstalk\\Values\\TubeStats::__construct()",
                        index + 1,
                        parameter,
                        "int",
                        other,
                    ));
                }
                None => {}
            }
        }
        let [
            current_jobs_urgent,
            current_jobs_ready,
            current_jobs_reserved,
            current_jobs_delayed,
            current_jobs_buried,
            total_jobs,
            current_using,
            current_waiting,
            current_watching,
            pause,
            cmd_delete,
            cmd_pause_tube,
            pause_time_left,
        ] = values;
        Ok(Self {
            name,
            current_jobs_urgent,
            current_jobs_ready,
            current_jobs_reserved,
            current_jobs_delayed,
            current_jobs_buried,
            total_jobs,
            current_using,
            current_waiting,
            current_watching,
            pause,
            cmd_delete,
            cmd_pause_tube,
            pause_time_left,
        })
    }

    fn tube_name(name: &str) -> Result<TubeName> {
        TubeName::new(name)
    }
}

/// `TubeCommandTemplate`: a command line with a `{tube}` placeholder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TubeCommandTemplate {
    value: String,
}

impl TubeCommandTemplate {
    const PLACEHOLDER: &'static str = "{tube}";

    /// `new TubeCommandTemplate($value)`.
    pub fn new(value: &str) -> Result<Self> {
        if !value.contains(Self::PLACEHOLDER) {
            return Err(Error::InvalidArgument(
                "Tube command template must contain tube name placeholder".to_owned(),
            ));
        }
        Ok(Self {
            value: value.to_owned(),
        })
    }

    /// `render()`: the template with the tube's name.
    #[must_use]
    pub fn render(&self, tube_name: &TubeName) -> String {
        self.value.replace(Self::PLACEHOLDER, tube_name.value())
    }

    /// The template of a command of this crate, whose text has the
    /// placeholder.
    pub(crate) fn known(value: String) -> Self {
        debug_assert!(
            value.contains(Self::PLACEHOLDER),
            "a command template names {{tube}}"
        );
        Self { value }
    }
}
