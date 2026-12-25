//! `ConstructWithConnectionObjectTests`: a connection dispatches after a
//! disconnect (it reconnects).
//!
//! Upstream: pda/pheanstalk tests/Integration/ConstructWithConnectionObjectTests.php

use php2rs_pheanstalk_pheanstalk::command::UseCommand;
use php2rs_pheanstalk_pheanstalk::{Connection, TubeName};

/// `testDispatchCommandAfterDisconnect()`.
pub fn dispatch_command_after_disconnect(connection: &Connection) {
    connection.connect().unwrap();
    connection.disconnect();
    connection
        .dispatch_command(&UseCommand::new(&TubeName::new("tube5").unwrap()), None)
        .unwrap();
}
