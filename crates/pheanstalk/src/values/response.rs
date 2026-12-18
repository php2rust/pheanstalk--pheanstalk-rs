//! A response of beanstalkd: its type, its argument and its data.
//!
//! Upstream: pda/pheanstalk src/Values/ResponseType.php src/Values/RawResponse.php src/Values/Success.php src/Contract/ResponseInterface.php src/Contract/JobIdResponseInterface.php src/Contract/JobResponseInterface.php

use crate::exception::{Error, Result};
use crate::parser::is_digits;

/// The `ResponseType` enum: the first word of a response line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResponseType {
    /// `OUT_OF_MEMORY` (a global error).
    OutOfMemory,
    /// `INTERNAL_ERROR` (a global error).
    InternalError,
    /// `DRAINING`.
    Draining,
    /// `BAD_FORMAT` (a global error).
    BadFormat,
    /// `UNKNOWN_COMMAND` (a global error).
    UnknownCommand,
    /// `INSERTED`.
    Inserted,
    /// `BURIED`.
    Buried,
    /// `EXPECTED_CRLF`.
    ExpectedCrlf,
    /// `JOB_TOO_BIG`.
    JobTooBig,
    /// `USING`.
    Using,
    /// `DEADLINE_SOON`.
    DeadlineSoon,
    /// `RESERVED`.
    Reserved,
    /// `DELETED`.
    Deleted,
    /// `NOT_FOUND`.
    NotFound,
    /// `RELEASED`.
    Released,
    /// `WATCHING`.
    Watching,
    /// `NOT_IGNORED`.
    NotIgnored,
    /// `FOUND`.
    Found,
    /// `KICKED`.
    Kicked,
    /// `OK`.
    Ok,
    /// `TIMED_OUT`.
    TimedOut,
    /// `TOUCHED`.
    Touched,
    /// `PAUSED`.
    Paused,
}

impl ResponseType {
    /// `ResponseType::cases()`, in declaration order.
    pub const CASES: [Self; 23] = [
        Self::OutOfMemory,
        Self::InternalError,
        Self::Draining,
        Self::BadFormat,
        Self::UnknownCommand,
        Self::Inserted,
        Self::Buried,
        Self::ExpectedCrlf,
        Self::JobTooBig,
        Self::Using,
        Self::DeadlineSoon,
        Self::Reserved,
        Self::Deleted,
        Self::NotFound,
        Self::Released,
        Self::Watching,
        Self::NotIgnored,
        Self::Found,
        Self::Kicked,
        Self::Ok,
        Self::TimedOut,
        Self::Touched,
        Self::Paused,
    ];

    /// The backing value (`->value`).
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::OutOfMemory => "OUT_OF_MEMORY",
            Self::InternalError => "INTERNAL_ERROR",
            Self::Draining => "DRAINING",
            Self::BadFormat => "BAD_FORMAT",
            Self::UnknownCommand => "UNKNOWN_COMMAND",
            Self::Inserted => "INSERTED",
            Self::Buried => "BURIED",
            Self::ExpectedCrlf => "EXPECTED_CRLF",
            Self::JobTooBig => "JOB_TOO_BIG",
            Self::Using => "USING",
            Self::DeadlineSoon => "DEADLINE_SOON",
            Self::Reserved => "RESERVED",
            Self::Deleted => "DELETED",
            Self::NotFound => "NOT_FOUND",
            Self::Released => "RELEASED",
            Self::Watching => "WATCHING",
            Self::NotIgnored => "NOT_IGNORED",
            Self::Found => "FOUND",
            Self::Kicked => "KICKED",
            Self::Ok => "OK",
            Self::TimedOut => "TIMED_OUT",
            Self::Touched => "TOUCHED",
            Self::Paused => "PAUSED",
        }
    }

    /// The case name (`->name`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::OutOfMemory => "OutOfMemory",
            Self::InternalError => "InternalError",
            Self::Draining => "Draining",
            Self::BadFormat => "BadFormat",
            Self::UnknownCommand => "UnknownCommand",
            Self::Inserted => "Inserted",
            Self::Buried => "Buried",
            Self::ExpectedCrlf => "ExpectedCrlf",
            Self::JobTooBig => "JobTooBig",
            Self::Using => "Using",
            Self::DeadlineSoon => "DeadlineSoon",
            Self::Reserved => "Reserved",
            Self::Deleted => "Deleted",
            Self::NotFound => "NotFound",
            Self::Released => "Released",
            Self::Watching => "Watching",
            Self::NotIgnored => "NotIgnored",
            Self::Found => "Found",
            Self::Kicked => "Kicked",
            Self::Ok => "Ok",
            Self::TimedOut => "TimedOut",
            Self::Touched => "Touched",
            Self::Paused => "Paused",
        }
    }

    /// `ResponseType::tryFrom()`.
    #[must_use]
    pub fn try_from_value(value: &str) -> Option<Self> {
        Self::CASES.into_iter().find(|case| case.value() == value)
    }

    /// `ResponseType::from()`: PHP's `\ValueError` for an unknown value.
    pub fn from_value(value: &str) -> Result<Self> {
        Self::try_from_value(value).ok_or_else(|| {
            Error::Value(format!(
                "\"{value}\" is not a valid backing value for enum Pheanstalk\\Values\\ResponseType"
            ))
        })
    }

    /// `hasData()`: the response carries a data block.
    #[must_use]
    pub const fn has_data(self) -> bool {
        matches!(self, Self::Reserved | Self::Found | Self::Ok)
    }
}

/// The `int|string` argument of a response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Argument {
    /// A numeric argument, cast to an integer.
    Int(i64),
    /// Any other argument.
    String(String),
}

impl Argument {
    /// The argument as PHP's string conversion gives it.
    #[must_use]
    pub fn to_php_string(&self) -> String {
        match self {
            Self::Int(value) => value.to_string(),
            Self::String(value) => value.clone(),
        }
    }
}

/// `RawResponse`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawResponse {
    /// `$type`.
    pub response_type: ResponseType,
    /// `$argument`.
    pub argument: Option<Argument>,
    /// `$data`.
    pub data: Option<Vec<u8>>,
}

impl RawResponse {
    /// `new RawResponse($type, $argument, $data)`: a numeric argument (no
    /// leading zero, below `PHP_INT_MAX`) becomes an integer.
    #[must_use]
    pub fn new(response_type: ResponseType, argument: Option<&str>, data: Option<Vec<u8>>) -> Self {
        let argument = argument.map(|argument| {
            let numeric = is_digits(argument) && (!argument.starts_with('0') || argument == "0");
            match argument.parse::<i64>() {
                Ok(value) if numeric && value < i64::MAX => Argument::Int(value),
                _ => Argument::String(argument.to_owned()),
            }
        });
        Self {
            response_type,
            argument,
            data,
        }
    }

    /// `new RawResponse($type)`.
    #[must_use]
    pub fn of(response_type: ResponseType) -> Self {
        Self::new(response_type, None, None)
    }

    /// `is_int($response->argument)`: the integer argument.
    #[must_use]
    pub const fn int_argument(&self) -> Option<i64> {
        match self.argument {
            Some(Argument::Int(value)) => Some(value),
            _ => None,
        }
    }
}

/// `Success`: a command answered as expected, with nothing to return.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Success;
