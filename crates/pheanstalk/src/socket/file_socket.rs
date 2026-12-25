//! `FileSocket` and its two kinds: a PHP stream socket, opened with
//! `stream_socket_client()` (`StreamSocket`) or `fsockopen()`
//! (`FsockopenSocket`). Reads go through a buffer, as PHP's stream layer
//! does, so `fgets()` and `fread()` share it.
//!
//! Upstream's `read()` loops until it has the length asked for; PHP's
//! `fread()` returns an empty string at the end of the stream or on a
//! timeout, so upstream would loop for ever there. Here both are
//! `throwException()`'s error without a PHP error: `Socket error 0:
//! Unknown error`.
//!
//! Upstream: pda/pheanstalk src/Socket/FileSocket.php src/Socket/StreamSocket.php src/Socket/FsockopenSocket.php

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::time::Duration;

use super::socket_socket::rtrim;
use super::{ETIMEDOUT, UNIX_PREFIX, os_error, strerror};
use crate::contract::SocketInterface;
use crate::exception::{Error, Result};
use crate::values::timeout::Timeout;

/// `fgets($socket, 8192)` reads at most 8191 bytes.
const LINE_LENGTH: usize = 8191;

/// PHP's `E_NOTICE`, the type of `fwrite()`'s and `fread()`'s errors.
const E_NOTICE: i64 = 8;

/// A connected stream: TCP or Unix.
#[derive(Debug)]
enum Stream {
    Tcp(TcpStream),
    #[cfg(unix)]
    Unix(UnixStream),
}

impl Stream {
    /// `stream_set_timeout()`. A timeout of 0 times out at once; the
    /// standard library refuses 0, so it is one microsecond.
    fn set_timeout(&self, timeout: &Timeout) {
        let duration = if timeout.is_zero() {
            Duration::from_micros(1)
        } else {
            timeout.to_duration()
        };
        let _ = match self {
            Self::Tcp(stream) => stream.set_read_timeout(Some(duration)),
            #[cfg(unix)]
            Self::Unix(stream) => stream.set_read_timeout(Some(duration)),
        };
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(stream) => stream.read(buffer),
            #[cfg(unix)]
            Self::Unix(stream) => stream.read(buffer),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(stream) => stream.write(buffer),
            #[cfg(unix)]
            Self::Unix(stream) => stream.write(buffer),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Tcp(stream) => stream.flush(),
            #[cfg(unix)]
            Self::Unix(stream) => stream.flush(),
        }
    }
}

/// `FileSocket`: a socket over a PHP stream.
#[derive(Debug)]
pub struct FileSocket {
    socket: Option<BufReader<Stream>>,
    receive_timeout: Timeout,
}

impl FileSocket {
    fn new(stream: Stream, receive_timeout: Timeout) -> Self {
        stream.set_timeout(&receive_timeout);
        Self {
            socket: Some(BufReader::new(stream)),
            receive_timeout,
        }
    }

    /// `stream_socket_client()` and `fsockopen()`: connect to
    /// `unix://<path>`, or to every address of the host in turn.
    fn connect(host: &str, port: u16, connect_timeout: &Timeout) -> Result<Stream> {
        if let Some(path) = host.strip_prefix(UNIX_PREFIX) {
            return Self::connect_unix(path);
        }
        // An IPv6 address in brackets: the resolver gets the address.
        let host = host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(host);
        let addresses = (host, port).to_socket_addrs().map_err(|error| {
            let reason = error.to_string();
            let reason = reason
                .strip_prefix("failed to lookup address information: ")
                .unwrap_or(&reason);
            Error::connection(
                0,
                format!("php_network_getaddresses: getaddrinfo for {host} failed: {reason}"),
            )
        })?;
        let mut last = Error::connection(
            0,
            "php_network_getaddresses: getaddrinfo failed: No address found",
        );
        for address in addresses {
            // A timeout of 0 still connects when the connection is there at
            // once; the standard library refuses 0, so it is one microsecond.
            let timeout = connect_timeout.to_duration().max(Duration::from_micros(1));
            let connected = TcpStream::connect_timeout(&address, timeout);
            match connected {
                Ok(stream) => return Ok(Stream::Tcp(stream)),
                Err(error) if error.kind() == io::ErrorKind::TimedOut => {
                    last = Error::connection(ETIMEDOUT.into(), strerror(ETIMEDOUT));
                }
                Err(error) => {
                    let (code, text) = os_error(&error);
                    last = Error::connection(code.into(), text);
                }
            }
        }
        Err(last)
    }

    #[cfg(unix)]
    fn connect_unix(path: &str) -> Result<Stream> {
        UnixStream::connect(path)
            .map(Stream::Unix)
            .map_err(|error| {
                let (code, text) = os_error(&error);
                Error::connection(code.into(), text)
            })
    }

    #[cfg(not(unix))]
    fn connect_unix(_path: &str) -> Result<Stream> {
        Err(Error::connection(
            0,
            "Unix sockets are not supported on this platform",
        ))
    }

    fn get_socket(&mut self) -> Result<&mut BufReader<Stream>> {
        self.socket
            .as_mut()
            .ok_or_else(|| Error::connection(0, "The connection was closed"))
    }

    /// `throwException()` with no PHP error.
    fn unknown_error() -> Error {
        Error::connection(0, "Unknown error")
    }
}

impl SocketInterface for FileSocket {
    fn write(&mut self, mut data: &[u8]) -> Result<()> {
        let socket = self.get_socket()?.get_mut();
        let mut retries = 0;
        while !data.is_empty() && retries < 10 {
            match socket.write(data) {
                Ok(0) => retries += 1,
                Ok(written) => data = &data[written..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => {
                    let (code, text) = os_error(&error);
                    return Err(Error::connection(
                        E_NOTICE,
                        format!(
                            "fwrite(): Send of {} bytes failed with errno={code} {text}",
                            data.len()
                        ),
                    ));
                }
            }
        }
        if !data.is_empty() {
            return Err(Error::connection(0, "Write failed for 10 attempts"));
        }
        Ok(())
    }

    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        let socket = self.get_socket()?;
        let mut buffer = Vec::with_capacity(length);
        while buffer.len() < length {
            let mut chunk = vec![0; length - buffer.len()];
            match socket.read(&mut chunk) {
                Ok(0) => return Err(Self::unknown_error()),
                Ok(read) => buffer.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    return Err(Self::unknown_error());
                }
                Err(error) => {
                    let (code, text) = os_error(&error);
                    return Err(Error::connection(
                        E_NOTICE,
                        format!(
                            "fread(): Read of {} bytes failed with errno={code} {text}",
                            length - buffer.len()
                        ),
                    ));
                }
            }
        }
        Ok(buffer)
    }

    fn get_line(&mut self, receive_timeout: Option<&Timeout>) -> Result<Vec<u8>> {
        let total = self.receive_timeout.add(receive_timeout);
        let own_timeout = self.receive_timeout;
        let socket = self.get_socket()?;
        socket.get_ref().set_timeout(&total);
        let mut line = Vec::new();
        while line.len() < LINE_LENGTH && line.last() != Some(&b'\n') {
            let available = match socket.fill_buf() {
                Ok(available) => available,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            if available.is_empty() {
                break;
            }
            let wanted = LINE_LENGTH - line.len();
            let take = available
                .iter()
                .take(wanted)
                .position(|byte| *byte == b'\n')
                .map_or_else(|| available.len().min(wanted), |newline| newline + 1);
            line.extend_from_slice(&available[..take]);
            socket.consume(take);
        }
        // fgets() returns false when it read nothing.
        if line.is_empty() {
            return Err(Self::unknown_error());
        }
        socket.get_ref().set_timeout(&own_timeout);
        Ok(rtrim(line))
    }

    fn disconnect(&mut self) {
        self.socket = None;
    }
}

/// `StreamSocket`: `stream_socket_client("tcp://$host:$port")`.
#[derive(Debug)]
pub struct StreamSocket(FileSocket);

impl StreamSocket {
    /// `new StreamSocket($host, $port, $connectTimeout, $receiveTimeout)`.
    pub fn new(
        host: &str,
        port: u16,
        connect_timeout: &Timeout,
        receive_timeout: Timeout,
    ) -> Result<Self> {
        Ok(Self(FileSocket::new(
            FileSocket::connect(host, port, connect_timeout)?,
            receive_timeout,
        )))
    }
}

/// `FsockopenSocket`: `fsockopen($host, $port)` (port -1 for a Unix
/// socket). The host can start with `tcp://`, as `fsockopen()` permits.
#[derive(Debug)]
pub struct FsockopenSocket(FileSocket);

impl FsockopenSocket {
    /// `new FsockopenSocket($host, $port, $connectTimeout, $readTimeout)`.
    pub fn new(
        host: &str,
        port: u16,
        connect_timeout: &Timeout,
        read_timeout: Timeout,
    ) -> Result<Self> {
        Ok(Self(FileSocket::new(
            FileSocket::connect(
                host.strip_prefix("tcp://").unwrap_or(host),
                port,
                connect_timeout,
            )?,
            read_timeout,
        )))
    }
}

macro_rules! delegate_socket {
    ($name:ident) => {
        impl SocketInterface for $name {
            fn write(&mut self, data: &[u8]) -> Result<()> {
                self.0.write(data)
            }

            fn read(&mut self, length: usize) -> Result<Vec<u8>> {
                self.0.read(length)
            }

            fn get_line(&mut self, read_timeout: Option<&Timeout>) -> Result<Vec<u8>> {
                self.0.get_line(read_timeout)
            }

            fn disconnect(&mut self) {
                self.0.disconnect();
            }
        }
    };
}

delegate_socket!(StreamSocket);
delegate_socket!(FsockopenSocket);
