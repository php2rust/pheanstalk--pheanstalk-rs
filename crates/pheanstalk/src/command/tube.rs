//! The commands about one tube.
//!
//! Upstream: pda/pheanstalk src/Command/IgnoreCommand.php src/Command/PauseTubeCommand.php src/Command/StatsTubeCommand.php src/Command/UseCommand.php src/Command/WatchCommand.php

use super::TubeCommand;
use crate::contract::{CommandInterface, Interpret};
use crate::exception::{Error, Result, malformed};
use crate::parser::YamlDictionaryParser;
use crate::values::response::{RawResponse, ResponseType, Success};
use crate::values::tube::{TubeCommandTemplate, TubeName, TubeStats};

macro_rules! tube_command {
    ($(#[$doc:meta])* $name:ident, $template:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            tube: TubeName,
        }

        impl $name {
            #[doc = concat!("`new ", stringify!($name), "($tube)`.")]
            #[must_use]
            pub fn new(tube: &TubeName) -> Self {
                Self { tube: tube.clone() }
            }
        }

        impl CommandInterface for $name {
            fn get_command_line(&self) -> String {
                self.tube_command_line()
            }
        }

        impl TubeCommand for $name {
            fn tube(&self) -> &TubeName {
                &self.tube
            }

            fn get_command_template(&self) -> TubeCommandTemplate {
                TubeCommandTemplate::known($template.to_owned())
            }
        }
    };
}

tube_command!(
    /// `IgnoreCommand`.
    IgnoreCommand,
    "ignore {tube}"
);

impl Interpret for IgnoreCommand {
    type Output = i64;

    fn interpret(&self, response: &RawResponse) -> Result<i64> {
        if response.response_type == ResponseType::Watching
            && let Some(count) = response.int_argument()
        {
            return Ok(count);
        }
        Err(match response.response_type {
            ResponseType::NotIgnored => Error::NotIgnored,
            ResponseType::Watching => malformed::EXPECTED_INTEGER_ARGUMENT,
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}

/// `PauseTubeCommand`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseTubeCommand {
    tube: TubeName,
    delay: i64,
}

impl PauseTubeCommand {
    /// `new PauseTubeCommand($tube, $delay)`.
    #[must_use]
    pub fn new(tube: &TubeName, delay: i64) -> Self {
        Self {
            tube: tube.clone(),
            delay,
        }
    }
}

impl CommandInterface for PauseTubeCommand {
    fn get_command_line(&self) -> String {
        self.tube_command_line()
    }
}

impl TubeCommand for PauseTubeCommand {
    fn tube(&self) -> &TubeName {
        &self.tube
    }

    fn get_command_template(&self) -> TubeCommandTemplate {
        TubeCommandTemplate::known(format!("pause-tube {{tube}} {}", self.delay))
    }
}

impl Interpret for PauseTubeCommand {
    type Output = Success;

    fn interpret(&self, response: &RawResponse) -> Result<Success> {
        match response.response_type {
            ResponseType::NotFound => Err(Error::tube_not_found_for(&self.tube)),
            ResponseType::Paused => Ok(Success),
            other => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

tube_command!(
    /// `StatsTubeCommand`.
    StatsTubeCommand,
    "stats-tube {tube}"
);

impl Interpret for StatsTubeCommand {
    type Output = TubeStats;

    fn interpret(&self, response: &RawResponse) -> Result<TubeStats> {
        if response.response_type == ResponseType::Ok
            && let Some(data) = &response.data
        {
            return TubeStats::from_beanstalk_array(&YamlDictionaryParser::parse(data));
        }
        Err(match response.response_type {
            ResponseType::NotFound => Error::tube_not_found_for(&self.tube),
            ResponseType::Ok => malformed::EXPECTED_DATA,
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}

tube_command!(
    /// `UseCommand`.
    UseCommand,
    "use {tube}"
);

impl Interpret for UseCommand {
    type Output = TubeName;

    fn interpret(&self, response: &RawResponse) -> Result<TubeName> {
        match (response.response_type, &response.argument) {
            (ResponseType::Using, Some(argument)) => TubeName::new(&argument.to_php_string()),
            (ResponseType::Using, None) => Err(malformed::EXPECTED_INTEGER_ARGUMENT),
            (other, _) => Err(Error::UnsupportedResponse(Some(other))),
        }
    }
}

tube_command!(
    /// `WatchCommand`.
    WatchCommand,
    "watch {tube}"
);

impl Interpret for WatchCommand {
    type Output = i64;

    fn interpret(&self, response: &RawResponse) -> Result<i64> {
        if response.response_type == ResponseType::Watching
            && let Some(count) = response.int_argument()
        {
            return Ok(count);
        }
        Err(match response.response_type {
            ResponseType::Watching => malformed::EXPECTED_INTEGER_ARGUMENT,
            other => Error::UnsupportedResponse(Some(other)),
        })
    }
}
