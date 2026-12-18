//! The three socket implementations.
//!
//! They run over the standard library's and socket2's sockets:
//! [`SocketSocket`] (ext-sockets), [`StreamSocket`]
//! (`stream_socket_client()`) and [`FsockopenSocket`] (`fsockopen()`).
//! A host `unix://<path>` is a Unix socket.
//!
//! Upstream: none

mod file_socket;
mod socket_socket;

use std::io;
use std::time::Duration;

pub use file_socket::{FileSocket, FsockopenSocket, StreamSocket};
pub use socket_socket::SocketSocket;

use crate::values::timeout::Timeout;

/// The prefix of a Unix socket host.
pub(crate) const UNIX_PREFIX: &str = "unix://";

/// `socket_strerror()` / `strerror()`: the system's text for an error
/// number.
pub(crate) fn strerror(code: i32) -> String {
    if code == 0 {
        return "Success".to_owned();
    }
    let text = io::Error::from_raw_os_error(code).to_string();
    match text.rfind(" (os error ") {
        Some(end) => text[..end].to_owned(),
        None => text,
    }
}

/// The error number and text of an I/O error.
pub(crate) fn os_error(error: &io::Error) -> (i32, String) {
    match error.raw_os_error() {
        Some(code) => (code, strerror(code)),
        None if error.kind() == io::ErrorKind::TimedOut => (ETIMEDOUT, strerror(ETIMEDOUT)),
        None => (0, error.to_string()),
    }
}

/// `ETIMEDOUT` (Linux).
pub(crate) const ETIMEDOUT: i32 = 110;

/// A socket timeout option: `SO_RCVTIMEO`/`SO_SNDTIMEO` of 0 means none.
pub(crate) fn socket_timeout(timeout: &Timeout) -> Option<Duration> {
    if timeout.is_zero() {
        None
    } else {
        Some(timeout.to_duration())
    }
}
