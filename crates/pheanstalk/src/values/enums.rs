//! The `CommandType` and `SocketImplementation` enums.
//!
//! Upstream: pda/pheanstalk src/Values/CommandType.php src/Values/SocketImplementation.php

/// The `CommandType` enum: the names of beanstalkd's commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "each case is the command it names")]
pub enum CommandType {
    Put,
    Use,
    Reserve,
    ReserveWithTimeout,
    ReserveJob,
    Delete,
    Release,
    Touch,
    Bury,
    Watch,
    Ignore,
    Peek,
    PeekReady,
    PeekBuried,
    PeekDelayed,
    Kick,
    KickJob,
    StatsJob,
    Stats,
    StatsTube,
    ListTubes,
    ListTubeUsed,
    ListTubesWatched,
    PauseTube,
}

impl CommandType {
    /// The backing value: the command's name.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Put => "put",
            Self::Use => "use",
            Self::Reserve => "reserve",
            Self::ReserveWithTimeout => "reserve-with-timeout",
            Self::ReserveJob => "reserve-job",
            Self::Delete => "delete",
            Self::Release => "release",
            Self::Touch => "touch",
            Self::Bury => "bury",
            Self::Watch => "watch",
            Self::Ignore => "ignore",
            Self::Peek => "peek",
            Self::PeekReady => "peek-ready",
            Self::PeekBuried => "peek-buried",
            Self::PeekDelayed => "peek-delayed",
            Self::Kick => "kick",
            Self::KickJob => "kick-job",
            Self::StatsJob => "stats-job",
            Self::Stats => "stats",
            Self::StatsTube => "stats-tube",
            Self::ListTubes => "list-tubes",
            Self::ListTubeUsed => "list-tube-used",
            Self::ListTubesWatched => "list-tubes-watched",
            Self::PauseTube => "pause-tube",
        }
    }
}

/// The `SocketImplementation` enum: which PHP socket API a socket uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketImplementation {
    /// `stream_socket_client()` (`StreamSocket`).
    Stream,
    /// ext-sockets (`SocketSocket`).
    Socket,
    /// `fsockopen()` (`FsockopenSocket`).
    Fsockopen,
}

impl SocketImplementation {
    /// `SocketImplementation::cases()`.
    pub const CASES: [Self; 3] = [Self::Stream, Self::Socket, Self::Fsockopen];
}
