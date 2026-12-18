//! `SocketFactory`: makes connected sockets of one implementation.
//!
//! Upstream: pda/pheanstalk src/SocketFactory.php

use crate::contract::{DEFAULT_PORT, SocketFactoryInterface, SocketInterface};
use crate::exception::Result;
use crate::socket::{FsockopenSocket, SocketSocket, StreamSocket};
use crate::values::SocketImplementation;
use crate::values::timeout::Timeout;

/// `SocketFactory::DEFAULT_TIMEOUT`: 10 seconds.
const DEFAULT_TIMEOUT: Timeout = Timeout::seconds_only(10);

/// `SocketFactory`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketFactory {
    host: String,
    port: u16,
    /// `$implementation`.
    pub implementation: SocketImplementation,
    connect_timeout: Timeout,
    receive_timeout: Timeout,
    send_timeout: Timeout,
}

impl SocketFactory {
    /// `new SocketFactory($host, $port, $implementation, $connectTimeout,
    /// $receiveTimeout, $sendTimeout)`: the implementation is detected
    /// when not given, and each timeout is 10 seconds by default. The send
    /// timeout is used by [`SocketSocket`] only.
    #[must_use]
    pub fn new(
        host: &str,
        port: u16,
        implementation: Option<SocketImplementation>,
        connect_timeout: Option<Timeout>,
        receive_timeout: Option<Timeout>,
        send_timeout: Option<Timeout>,
    ) -> Self {
        Self {
            host: host.to_owned(),
            port,
            implementation: implementation.unwrap_or_else(Self::detect_implementation),
            connect_timeout: connect_timeout.unwrap_or(DEFAULT_TIMEOUT),
            receive_timeout: receive_timeout.unwrap_or(DEFAULT_TIMEOUT),
            send_timeout: send_timeout.unwrap_or(DEFAULT_TIMEOUT),
        }
    }

    /// `new SocketFactory($host)`: the default port, implementation and
    /// timeouts.
    #[must_use]
    pub fn for_host(host: &str) -> Self {
        Self::new(host, DEFAULT_PORT, None, None, None, None)
    }

    /// `detectImplementation()`: ext-sockets is preferred, and the
    /// standard library always has it (so `NoImplementationException`
    /// cannot happen).
    const fn detect_implementation() -> SocketImplementation {
        SocketImplementation::Socket
    }
}

impl SocketFactoryInterface for SocketFactory {
    fn create(&self) -> Result<Box<dyn SocketInterface>> {
        Ok(match self.implementation {
            SocketImplementation::Socket => Box::new(SocketSocket::new(
                &self.host,
                self.port,
                &self.connect_timeout,
                &self.send_timeout,
                self.receive_timeout,
            )?),
            SocketImplementation::Stream => Box::new(StreamSocket::new(
                &self.host,
                self.port,
                &self.connect_timeout,
                self.receive_timeout,
            )?),
            SocketImplementation::Fsockopen => Box::new(FsockopenSocket::new(
                &self.host,
                self.port,
                &self.connect_timeout,
                self.receive_timeout,
            )?),
        })
    }
}
