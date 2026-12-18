//! `SocketSocket`: a socket of PHP's ext-sockets, here a [`socket2`]
//! socket with the same options: `SO_KEEPALIVE`, the connect timeout as
//! `SO_SNDTIMEO`/`SO_RCVTIMEO` while connecting (a blocking `connect()`
//! honours it), then the send and receive timeouts.
//!
//! Upstream: pda/pheanstalk src/Socket/SocketSocket.php

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};

use socket2::{Domain, Protocol, SockAddr, Socket, Type};

use super::{UNIX_PREFIX, os_error, socket_timeout, strerror};
use crate::contract::SocketInterface;
use crate::exception::{Error, Result};
use crate::values::timeout::Timeout;

/// `SocketSocket`.
#[derive(Debug)]
pub struct SocketSocket {
    socket: Option<Socket>,
    receive_timeout: Timeout,
}

impl SocketSocket {
    /// `new SocketSocket($host, $port, $connectTimeout, $sendTimeout,
    /// $receiveTimeout)`: a connected socket.
    pub fn new(
        host: &str,
        port: u16,
        connect_timeout: &Timeout,
        send_timeout: &Timeout,
        receive_timeout: Timeout,
    ) -> Result<Self> {
        let unix_path = host.strip_prefix(UNIX_PREFIX);
        let created = if unix_path.is_some() {
            Socket::new(Domain::UNIX, Type::STREAM, None)
        } else {
            Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))
        };
        let socket = created.map_err(|error| {
            let (code, text) = os_error(&error);
            Error::connection(code.into(), format!("Failed to create socket: {text}"))
        })?;
        // setsockopt() failures are warnings in PHP, which carries on.
        let _ = socket.set_keepalive(true);
        let _ = socket.set_write_timeout(socket_timeout(connect_timeout));
        let _ = socket.set_read_timeout(socket_timeout(connect_timeout));
        match unix_path {
            None => {
                let address = Self::gethostbynamel(host).ok_or_else(|| {
                    Error::connection(0, format!("Could not resolve hostname {host}"))
                })?;
                socket
                    .connect(&SockAddr::from(SocketAddr::new(address.into(), port)))
                    .map_err(|error| {
                        Self::exception(&error, Some("Connection failed or timed out"))
                    })?;
            }
            Some(path) => {
                let address =
                    SockAddr::unix(path).map_err(|error| Self::exception(&error, None))?;
                socket
                    .connect(&address)
                    .map_err(|error| Self::exception(&error, None))?;
            }
        }
        let _ = socket.set_write_timeout(socket_timeout(send_timeout));
        let _ = socket.set_read_timeout(socket_timeout(&receive_timeout));
        Ok(Self {
            socket: Some(socket),
            receive_timeout,
        })
    }

    /// `gethostbynamel($host)[0]`: the first IPv4 address of the host.
    fn gethostbynamel(host: &str) -> Option<Ipv4Addr> {
        (host, 0)
            .to_socket_addrs()
            .ok()?
            .find_map(|address| match address {
                SocketAddr::V4(address) => Some(*address.ip()),
                SocketAddr::V6(_) => None,
            })
    }

    /// `throwException()`: `socket_last_error()` and its text.
    fn exception(error: &io::Error, prefix: Option<&str>) -> Error {
        let (code, text) = os_error(error);
        Error::connection(
            code.into(),
            prefix.map_or_else(|| text.clone(), |prefix| format!("{prefix}: {text}")),
        )
    }

    /// The error of a read that returned nothing: `socket_last_error()`
    /// is still 0.
    fn closed_by_peer() -> Error {
        Error::connection(0, strerror(0))
    }

    fn get_socket(&mut self) -> Result<&mut Socket> {
        self.socket
            .as_mut()
            .ok_or_else(|| Error::connection(0, "The connection was closed"))
    }
}

impl SocketInterface for SocketSocket {
    fn write(&mut self, mut data: &[u8]) -> Result<()> {
        let socket = self.get_socket()?;
        while !data.is_empty() {
            match socket.write(data) {
                Ok(written) => data = &data[written..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(Self::exception(&error, None)),
            }
        }
        Ok(())
    }

    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        let socket = self.get_socket()?;
        let mut buffer = Vec::with_capacity(length);
        while buffer.len() < length {
            let mut chunk = vec![0; length - buffer.len()];
            match socket.read(&mut chunk) {
                Ok(0) => return Err(Self::closed_by_peer()),
                Ok(read) => buffer.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(Self::exception(&error, None)),
            }
        }
        Ok(buffer)
    }

    fn get_line(&mut self, read_timeout: Option<&Timeout>) -> Result<Vec<u8>> {
        let total = self.receive_timeout.add(read_timeout);
        let receive_timeout = self.receive_timeout;
        let socket = self.get_socket()?;
        let _ = socket.set_read_timeout(socket_timeout(&total));
        let mut buffer = Vec::new();
        loop {
            let mut byte = [0_u8; 1];
            match socket.read(&mut byte) {
                Ok(0) => return Err(Self::closed_by_peer()),
                Ok(_) => {
                    buffer.push(byte[0]);
                    if byte[0] == b'\n' {
                        break;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(Self::exception(&error, None)),
            }
        }
        let _ = socket.set_read_timeout(socket_timeout(&receive_timeout));
        Ok(rtrim(buffer))
    }

    fn disconnect(&mut self) {
        self.socket = None;
    }
}

/// PHP's `rtrim()` with its default characters.
pub fn rtrim(mut line: Vec<u8>) -> Vec<u8> {
    while line
        .last()
        .is_some_and(|byte| b" \t\n\r\0\x0B".contains(byte))
    {
        line.pop();
    }
    line
}
