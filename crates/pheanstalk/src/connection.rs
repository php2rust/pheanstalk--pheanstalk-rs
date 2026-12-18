//! `Connection`: a connection to a beanstalkd server over any socket.
//!
//! It makes its socket with its factory on first use, dispatches
//! commands and reads the response into a [`RawResponse`]. The socket is
//! behind a lock, so a connection is shared by `&self` (upstream's
//! clients share one connection object).
//!
//! Upstream: pda/pheanstalk src/Connection.php

use std::fmt;
use std::sync::{self, Mutex, MutexGuard};

use crate::contract::{CommandInterface, SocketFactoryInterface, SocketInterface};
use crate::exception::{Error, Result, malformed};
use crate::parser::string_to_int;
use crate::values::response::{RawResponse, ResponseType};
use crate::values::timeout::Timeout;

const CRLF: &[u8] = b"\r\n";
const CRLF_LENGTH: usize = 2;

/// A connection shared by the clients of one `Pheanstalk`.
#[expect(
    clippy::disallowed_types,
    reason = "upstream's clients share one Connection object; each holds it for its whole life"
)]
pub type SharedConnection = sync::Arc<Connection>;

/// `Connection`.
pub struct Connection {
    factory: Box<dyn SocketFactoryInterface>,
    socket: Mutex<Option<Box<dyn SocketInterface>>>,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection").finish_non_exhaustive()
    }
}

impl Connection {
    /// `new Connection($factory)`.
    #[must_use]
    pub fn new(factory: Box<dyn SocketFactoryInterface>) -> Self {
        Self {
            factory,
            socket: Mutex::new(None),
        }
    }

    /// The socket slot. A lock poisoned by a panic in a socket call
    /// leaves the socket in an unknown state: it counts as closed.
    fn lock(&self) -> Result<MutexGuard<'_, Option<Box<dyn SocketInterface>>>> {
        self.socket
            .lock()
            .map_err(|_| Error::connection(0, "The connection was closed"))
    }

    /// `connect()`: connect the socket; dispatching a command does it
    /// too.
    pub fn connect(&self) -> Result<()> {
        let mut socket = self.lock()?;
        Self::get_socket(self.factory.as_ref(), &mut socket)?;
        drop(socket);
        Ok(())
    }

    /// `disconnect()`: later socket operations make a new connection.
    pub fn disconnect(&self) {
        if let Ok(mut socket) = self.lock() {
            Self::disconnect_socket(&mut socket);
        }
    }

    fn disconnect_socket(socket: &mut Option<Box<dyn SocketInterface>>) {
        if let Some(mut connected) = socket.take() {
            connected.disconnect();
        }
    }

    /// `dispatchCommand()`: send the command (and its data) and read the
    /// response. A connection error disconnects the socket.
    pub fn dispatch_command(
        &self,
        command: &dyn CommandInterface,
        timeout: Option<&Timeout>,
    ) -> Result<RawResponse> {
        let mut guard = self.lock()?;
        let socket = Self::get_socket(self.factory.as_ref(), &mut guard)?;
        let command_line = command.get_command_line();
        let mut buffer = command_line.clone().into_bytes();
        buffer.extend_from_slice(CRLF);
        if let Some(data) = command.get_data() {
            buffer.extend_from_slice(data);
            buffer.extend_from_slice(CRLF);
        }
        let result = socket
            .write(&buffer)
            .and_then(|()| Self::read_raw_response(socket, &command_line, timeout));
        if let Err(Error::Connection { .. }) = &result {
            Self::disconnect_socket(&mut guard);
        }
        drop(guard);
        result
    }

    fn read_data(socket: &mut dyn SocketInterface, length: usize) -> Result<Vec<u8>> {
        let result = socket.read(length)?;
        if socket.read(CRLF_LENGTH)? != CRLF {
            return Err(Error::Client(format!(
                "Expected {CRLF_LENGTH} bytes of CRLF after {length} bytes of data"
            )));
        }
        Ok(result)
    }

    fn read_raw_response(
        socket: &mut dyn SocketInterface,
        command_line: &str,
        timeout: Option<&Timeout>,
    ) -> Result<RawResponse> {
        // This is always a simple line of a response type name and 0 - 2
        // optional numerical arguments.
        let response_line = String::from_utf8_lossy(&socket.get_line(timeout)?).into_owned();
        let mut response_parts: Vec<&str> = response_line.split(' ').collect();
        let response_type = ResponseType::from_value(response_parts.remove(0))?;
        let data = if response_type.has_data() {
            // `(int) array_pop($responseParts)`: no part is (int) null, 0.
            let data_length = response_parts.pop().map_or(0, string_to_int);
            let Ok(data_length) = usize::try_from(data_length) else {
                return Err(malformed::NEGATIVE_DATA_LENGTH);
            };
            Some(Self::read_data(socket, data_length)?)
        } else {
            None
        };
        match response_type {
            ResponseType::OutOfMemory => Err(Error::ServerOutOfMemory),
            ResponseType::InternalError => Err(Error::ServerInternalError),
            ResponseType::BadFormat => Err(Error::ServerBadFormat(command_line.to_owned())),
            ResponseType::UnknownCommand => Err(Error::ServerUnknownCommand),
            _ => Ok(RawResponse::new(response_type, response_parts.pop(), data)),
        }
    }

    /// The socket, made by the factory when there is none.
    fn get_socket<'a>(
        factory: &dyn SocketFactoryInterface,
        socket: &'a mut Option<Box<dyn SocketInterface>>,
    ) -> Result<&'a mut (dyn SocketInterface + 'static)> {
        if socket.is_none() {
            *socket = Some(factory.create()?);
        }
        socket
            .as_deref_mut()
            .ok_or_else(|| Error::connection(0, "The connection was closed"))
    }
}
