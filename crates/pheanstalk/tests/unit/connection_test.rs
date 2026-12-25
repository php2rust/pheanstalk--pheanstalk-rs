//! ConnectionTest.php. The mocked socket and factory count their calls,
//! as PHPUnit's `expects()` does.
//!
//! Upstream: pda/pheanstalk tests/Unit/ConnectionTest.php

use std::collections::VecDeque;
#[expect(clippy::disallowed_types, reason = "see `Shared`")]
use std::sync::Arc;
use std::sync::Mutex;

use php2rs_pheanstalk_pheanstalk::command::UseCommand;
use php2rs_pheanstalk_pheanstalk::contract::{SocketFactoryInterface, SocketInterface};
use php2rs_pheanstalk_pheanstalk::values::response::ResponseType;
use php2rs_pheanstalk_pheanstalk::{Connection, Error, Result, Timeout, TubeName};

/// What the mocked socket was asked and will answer.
#[derive(Debug, Default)]
struct Calls {
    writes: usize,
    get_lines: usize,
    disconnects: usize,
    creates: usize,
    lines: VecDeque<String>,
    fail_first_write: bool,
}

#[expect(
    clippy::disallowed_types,
    reason = "the mocked socket must be `Send + 'static` and share its call counts with the test"
)]
type Shared = Arc<Mutex<Calls>>;

#[derive(Debug)]
struct MockSocket(Shared);

impl SocketInterface for MockSocket {
    fn write(&mut self, _data: &[u8]) -> Result<()> {
        let mut calls = self.0.lock().unwrap();
        calls.writes += 1;
        let fail = calls.fail_first_write;
        calls.fail_first_write = false;
        drop(calls);
        if fail {
            return Err(Error::connection(4, "Interrupted system call"));
        }
        Ok(())
    }

    fn read(&mut self, _length: usize) -> Result<Vec<u8>> {
        Ok(Vec::new())
    }

    fn get_line(&mut self, _read_timeout: Option<&Timeout>) -> Result<Vec<u8>> {
        let mut calls = self.0.lock().unwrap();
        calls.get_lines += 1;
        Ok(calls.lines.pop_front().unwrap_or_default().into_bytes())
    }

    fn disconnect(&mut self) {
        self.0.lock().unwrap().disconnects += 1;
    }
}

/// A factory that hands out the same mocked socket.
struct MockFactory(Shared);

impl SocketFactoryInterface for MockFactory {
    fn create(&self) -> Result<Box<dyn SocketInterface>> {
        self.0.lock().unwrap().creates += 1;
        Ok(Box::new(MockSocket(Shared::clone(&self.0))))
    }
}

fn connection(calls: &Shared) -> Connection {
    Connection::new(Box::new(MockFactory(Shared::clone(calls))))
}

fn shared(lines: &[&str]) -> Shared {
    Shared::new(Mutex::new(Calls {
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        ..Calls::default()
    }))
}

fn get_command() -> UseCommand {
    UseCommand::new(&TubeName::new("tube5").unwrap())
}

#[test]
fn testDisconnect() {
    let calls = shared(&[]);
    let connection = connection(&calls);
    connection.connect().unwrap();
    connection.disconnect();
    let (disconnects, creates) = {
        let calls = calls.lock().unwrap();
        (calls.disconnects, calls.creates)
    };
    assert_eq!(1, disconnects);
    assert!(creates >= 1);
}

#[test]
fn testReconnectAfterDispatch() {
    let calls = shared(&[ResponseType::Using.value()]);
    let connection = connection(&calls);
    connection.connect().unwrap();
    connection.disconnect();
    connection
        .dispatch_command(&UseCommand::new(&TubeName::new("foo").unwrap()), None)
        .unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(1, calls.disconnects);
    assert_eq!(1, calls.get_lines);
    assert_eq!(2, calls.creates);
}

/// `getConnection($line)`: the socket answers the line once and is
/// written to once.
fn dispatch_answered_by(line: &str) -> Error {
    let calls = shared(&[line]);
    let error = connection(&calls)
        .dispatch_command(&get_command(), None)
        .unwrap_err();
    let calls = calls.lock().unwrap();
    assert_eq!(1, calls.get_lines);
    assert_eq!(1, calls.writes);
    error
}

#[test]
fn testCommandsHandleOutOfMemory() {
    assert_eq!(
        Error::ServerOutOfMemory,
        dispatch_answered_by(ResponseType::OutOfMemory.value())
    );
}

#[test]
fn testCommandsHandleInternalError() {
    assert_eq!(
        Error::ServerInternalError,
        dispatch_answered_by(ResponseType::InternalError.value())
    );
}

#[test]
fn testCommandsHandleBadFormat() {
    assert_eq!(
        "Pheanstalk\\Exception\\ServerBadFormatException",
        dispatch_answered_by(ResponseType::BadFormat.value()).class()
    );
}

#[test]
fn testCommandsHandleUnknownCommand() {
    assert_eq!(
        Error::ServerUnknownCommand,
        dispatch_answered_by(ResponseType::UnknownCommand.value())
    );
}

#[test]
fn testSocketCloseOnIOError() {
    let calls = shared(&[ResponseType::Released.value()]);
    calls.lock().unwrap().fail_first_write = true;
    let connection = connection(&calls);
    let error = connection
        .dispatch_command(&get_command(), None)
        .unwrap_err();
    assert_eq!("Pheanstalk\\Exception\\ConnectionException", error.class());
    connection.dispatch_command(&get_command(), None).unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(2, calls.writes);
    assert_eq!(1, calls.disconnects);
    assert_eq!(1, calls.get_lines);
}
