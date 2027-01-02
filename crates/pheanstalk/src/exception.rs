//! Pheanstalk's exceptions, as one error type.
//!
//! Every variant is one upstream exception class; [`Error::class`] gives
//! its PHP name and [`Error::message`] its `getMessage()`. The base
//! classes are the predicates [`Error::is_pheanstalk_exception`] (an
//! `instanceof Pheanstalk\Exception`), [`Error::is_client_exception`] and
//! [`Error::is_server_exception`]. Three variants are PHP's own errors
//! that upstream lets through: `\InvalidArgumentException`, `\ValueError`
//! and `\TypeError`.
//!
//! Upstream: pda/pheanstalk src/Exception.php src/Exception/ClientException.php src/Exception/ConnectionException.php src/Exception/DeadlineSoonException.php src/Exception/ExpectedCrlfException.php src/Exception/JobBuriedException.php src/Exception/JobNotFoundException.php src/Exception/JobTooBigException.php src/Exception/MalformedResponseException.php src/Exception/NoImplementationException.php src/Exception/NotIgnoredException.php src/Exception/ServerBadFormatException.php src/Exception/ServerDrainingException.php src/Exception/ServerException.php src/Exception/ServerInternalErrorException.php src/Exception/ServerOutOfMemoryException.php src/Exception/ServerUnknownCommandException.php src/Exception/TimedOutException.php src/Exception/TubeNotFoundException.php src/Exception/UnsupportedResponseException.php

use std::{error, fmt, result};

use crate::values::job::JobId;
use crate::values::response::ResponseType;
use crate::values::tube::TubeName;

/// The result type of this crate.
pub type Result<T, E = Error> = result::Result<T, E>;

/// An exception of Pheanstalk, or a PHP error it lets through.
#[expect(
    clippy::enum_variant_names,
    reason = "the variants are named after upstream's classes (ServerInternalErrorException)"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `Pheanstalk\Exception` itself, with a message.
    Exception(String),
    /// `Pheanstalk\Exception\ClientException` itself, with a message.
    Client(String),
    /// `Pheanstalk\Exception\ConnectionException`: a socket error, also a
    /// timeout. The connection is closed. The next command opens a new one,
    /// which uses and watches only the tube `default`: select the tubes
    /// again.
    Connection {
        /// The error number (`errno`), 0 when unknown.
        code: i64,
        /// The error text.
        text: String,
    },
    /// `DeadlineSoonException`: a job that this connection reserved has less
    /// than one second left, so the server does not give another job.
    DeadlineSoon,
    /// `ExpectedCrlfException`: the data of a job did not end as the protocol
    /// demands.
    ExpectedCrlf,
    /// `JobBuriedException`, with its public `jobId`: the server had no
    /// memory to put the new job into the queue, and buried it.
    JobBuried(JobId),
    /// `JobNotFoundException`: there is no such job, or its state or its
    /// owner does not permit the command.
    JobNotFound,
    /// `JobTooBigException`: the data of the job is larger than the limit of
    /// the server
    /// ([`ServerStats::max_job_size`](crate::ServerStats::max_job_size)).
    JobTooBig,
    /// `MalformedResponseException`, with one of its static messages.
    MalformedResponse(&'static str),
    /// `NoImplementationException`: PHP has no function to open a socket.
    /// This port never gives it.
    NoImplementation,
    /// `NotIgnoredException`: the only tube that the connection watches
    /// cannot be ignored.
    NotIgnored,
    /// `TimedOutException`: no job came in time.
    TimedOut,
    /// `TubeNotFoundException`: its public `tube` and its message.
    TubeNotFound {
        /// The tube, or `[unknown]`.
        tube: String,
        /// The message.
        message: String,
    },
    /// `UnsupportedResponseException`, for a response type or none.
    UnsupportedResponse(Option<ResponseType>),
    /// `Pheanstalk\Exception\ServerException` itself, with a message.
    Server(String),
    /// `ServerBadFormatException`, for a command line.
    ServerBadFormat(String),
    /// `ServerDrainingException`: the server is in drain mode and accepts no
    /// new jobs.
    ServerDraining,
    /// `ServerInternalErrorException`: an error inside the server.
    ServerInternalError,
    /// `ServerOutOfMemoryException`: the server has no memory for the job.
    ServerOutOfMemory,
    /// `ServerUnknownCommandException`: the server does not know the command;
    /// it can be an old version.
    ServerUnknownCommand,
    /// PHP's `\InvalidArgumentException`.
    InvalidArgument(String),
    /// PHP's `\ValueError` (an unknown backed enum value).
    Value(String),
    /// PHP's `\TypeError` (a value of the wrong type under
    /// `strict_types`).
    Type(String),
}

/// `TubeNotFoundException::UNKNOWN_TUBE`.
const UNKNOWN_TUBE: &str = "[unknown]";

impl Error {
    /// `new ConnectionException($errno, $errstr)`.
    #[must_use]
    pub fn connection(code: i64, text: impl Into<String>) -> Self {
        Self::Connection {
            code,
            text: text.into(),
        }
    }

    /// `new TubeNotFoundException($message)` with a message (`''` gives
    /// the default one).
    #[must_use]
    pub fn tube_not_found(message: &str) -> Self {
        Self::TubeNotFound {
            tube: UNKNOWN_TUBE.to_owned(),
            message: if message.is_empty() {
                format!("Tube \"{UNKNOWN_TUBE}\" not found.")
            } else {
                message.to_owned()
            },
        }
    }

    /// `new TubeNotFoundException($tube)` with a tube name.
    #[must_use]
    pub fn tube_not_found_for(tube: &TubeName) -> Self {
        Self::TubeNotFound {
            tube: tube.value().to_owned(),
            message: format!("Tube \"{}\" not found.", tube.value()),
        }
    }

    /// The PHP class name.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Exception(_) => "Pheanstalk\\Exception",
            Self::Client(_) => "Pheanstalk\\Exception\\ClientException",
            Self::Connection { .. } => "Pheanstalk\\Exception\\ConnectionException",
            Self::DeadlineSoon => "Pheanstalk\\Exception\\DeadlineSoonException",
            Self::ExpectedCrlf => "Pheanstalk\\Exception\\ExpectedCrlfException",
            Self::JobBuried(_) => "Pheanstalk\\Exception\\JobBuriedException",
            Self::JobNotFound => "Pheanstalk\\Exception\\JobNotFoundException",
            Self::JobTooBig => "Pheanstalk\\Exception\\JobTooBigException",
            Self::MalformedResponse(_) => "Pheanstalk\\Exception\\MalformedResponseException",
            Self::NoImplementation => "Pheanstalk\\Exception\\NoImplementationException",
            Self::NotIgnored => "Pheanstalk\\Exception\\NotIgnoredException",
            Self::TimedOut => "Pheanstalk\\Exception\\TimedOutException",
            Self::TubeNotFound { .. } => "Pheanstalk\\Exception\\TubeNotFoundException",
            Self::UnsupportedResponse(_) => "Pheanstalk\\Exception\\UnsupportedResponseException",
            Self::Server(_) => "Pheanstalk\\Exception\\ServerException",
            Self::ServerBadFormat(_) => "Pheanstalk\\Exception\\ServerBadFormatException",
            Self::ServerDraining => "Pheanstalk\\Exception\\ServerDrainingException",
            Self::ServerInternalError => "Pheanstalk\\Exception\\ServerInternalErrorException",
            Self::ServerOutOfMemory => "Pheanstalk\\Exception\\ServerOutOfMemoryException",
            Self::ServerUnknownCommand => "Pheanstalk\\Exception\\ServerUnknownCommandException",
            Self::InvalidArgument(_) => "InvalidArgumentException",
            Self::Value(_) => "ValueError",
            Self::Type(_) => "TypeError",
        }
    }

    /// `getMessage()`.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Exception(message)
            | Self::Client(message)
            | Self::Server(message)
            | Self::InvalidArgument(message)
            | Self::Value(message)
            | Self::Type(message)
            | Self::TubeNotFound { message, .. } => message.clone(),
            Self::Connection { code, text } => format!("Socket error {code}: {text}"),
            Self::MalformedResponse(message) => (*message).to_owned(),
            Self::UnsupportedResponse(Some(response_type)) => {
                format!(
                    "Response type {} is not supported for this command",
                    response_type.name()
                )
            }
            Self::ServerBadFormat(command_line) => format!("Bad format for command {command_line}"),
            Self::DeadlineSoon
            | Self::ExpectedCrlf
            | Self::JobBuried(_)
            | Self::JobNotFound
            | Self::JobTooBig
            | Self::NoImplementation
            | Self::NotIgnored
            | Self::TimedOut
            | Self::UnsupportedResponse(None)
            | Self::ServerDraining
            | Self::ServerInternalError
            | Self::ServerOutOfMemory
            | Self::ServerUnknownCommand => String::new(),
        }
    }

    /// `$e instanceof Pheanstalk\Exception`.
    #[must_use]
    pub const fn is_pheanstalk_exception(&self) -> bool {
        !matches!(
            self,
            Self::InvalidArgument(_) | Self::Value(_) | Self::Type(_)
        )
    }

    /// `$e instanceof ClientException`.
    #[must_use]
    pub const fn is_client_exception(&self) -> bool {
        matches!(
            self,
            Self::Client(_)
                | Self::Connection { .. }
                | Self::DeadlineSoon
                | Self::ExpectedCrlf
                | Self::JobBuried(_)
                | Self::JobNotFound
                | Self::JobTooBig
                | Self::MalformedResponse(_)
                | Self::NoImplementation
                | Self::NotIgnored
                | Self::TimedOut
                | Self::TubeNotFound { .. }
                | Self::UnsupportedResponse(_)
        )
    }

    /// `$e instanceof ServerException`.
    #[must_use]
    pub const fn is_server_exception(&self) -> bool {
        matches!(
            self,
            Self::Server(_)
                | Self::ServerBadFormat(_)
                | Self::ServerDraining
                | Self::ServerInternalError
                | Self::ServerOutOfMemory
                | Self::ServerUnknownCommand
        )
    }

    /// `JobBuriedException::$jobId`, for that exception.
    #[must_use]
    pub const fn job_id(&self) -> Option<&JobId> {
        match self {
            Self::JobBuried(job_id) => Some(job_id),
            _ => None,
        }
    }

    /// `TubeNotFoundException::$tube`, for that exception.
    #[must_use]
    pub fn tube(&self) -> Option<&str> {
        match self {
            Self::TubeNotFound { tube, .. } => Some(tube),
            _ => None,
        }
    }
}

/// `MalformedResponseException`'s static constructors.
pub mod malformed {
    use super::Error;

    /// `expectedDataAndIntegerArgument()`.
    pub const EXPECTED_DATA_AND_INTEGER_ARGUMENT: Error =
        Error::MalformedResponse("Expected the response to contain data and an integer argument");
    /// `negativeDataLength()`.
    pub const NEGATIVE_DATA_LENGTH: Error =
        Error::MalformedResponse("Data length cannot be negative");
    /// `expectedData()`.
    pub const EXPECTED_DATA: Error =
        Error::MalformedResponse("Expected the response to contain data");
    /// `expectedIntegerArgument()`.
    pub const EXPECTED_INTEGER_ARGUMENT: Error =
        Error::MalformedResponse("Argument should be of type integer");
    /// `expectedStringArgument()`.
    pub const EXPECTED_STRING_ARGUMENT: Error =
        Error::MalformedResponse("Argument should be of type string");
    /// `expectedArgument()`.
    pub const EXPECTED_ARGUMENT: Error =
        Error::MalformedResponse("Argument the response to contain an argument");
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self.message();
        if message.is_empty() {
            f.write_str(self.class())
        } else {
            write!(f, "{}: {message}", self.class())
        }
    }
}

impl error::Error for Error {}
