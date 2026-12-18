//! `ConstructWithConnectionObjectTests`: a connection dispatches after a
//! disconnect (it reconnects).
//!
//! Upstream: pda/pheanstalk tests/Integration/ConstructWithConnectionObjectTests.php

use pheanstalk::command::UseCommand;
use pheanstalk::{Connection, TubeName};

/// `testDispatchCommandAfterDisconnect()`.
pub fn dispatch_command_after_disconnect(connection: &Connection) {
    connection.connect().unwrap();
    connection.disconnect();
    connection
        .dispatch_command(&UseCommand::new(&TubeName::new("tube5").unwrap()), None)
        .unwrap();
}
