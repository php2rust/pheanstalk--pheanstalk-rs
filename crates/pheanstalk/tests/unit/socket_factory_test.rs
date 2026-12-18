//! SocketFactoryTest.php (unit).
//!
//! Upstream: pda/pheanstalk tests/Unit/SocketFactoryTest.php

use pheanstalk::{SocketFactory, SocketImplementation};

#[test]
fn testDetection() {
    let factory = SocketFactory::for_host("invalid host");
    assert_eq!(SocketImplementation::Socket, factory.implementation);
}
