//! SocketFactoryTest.php (integration): each implementation connects, and
//! a host that does not exist is a `ConnectionException` for each.
//!
//! Upstream: pda/pheanstalk tests/Integration/SocketFactoryTest.php

use php2rs_pheanstalk_pheanstalk::contract::SocketFactoryInterface;
use php2rs_pheanstalk_pheanstalk::{SocketFactory, SocketImplementation, Timeout};
use rstest::rstest;

use super::pheanstalk_test_base::host;

#[rstest]
#[case::d0(false, SocketImplementation::Socket, "SocketSocket")]
#[case::d1(false, SocketImplementation::Stream, "StreamSocket")]
#[case::d2(false, SocketImplementation::Fsockopen, "FsockopenSocket")]
#[case::d3(true, SocketImplementation::Socket, "SocketSocket")]
#[case::d4(true, SocketImplementation::Stream, "StreamSocket")]
#[case::d5(true, SocketImplementation::Fsockopen, "FsockopenSocket")]
fn testImplementations(
    #[case] unix: bool,
    #[case] implementation: SocketImplementation,
    #[case] expected: &str,
) {
    let Some(host) = host(unix) else {
        return;
    };
    let factory = SocketFactory::new(
        &host,
        php2rs_pheanstalk_pheanstalk::DEFAULT_PORT,
        Some(implementation),
        None,
        None,
        None,
    );
    let socket = factory.create().unwrap();
    // assertInstanceOf(): the Debug output starts with the type's name.
    assert!(format!("{socket:?}").starts_with(expected), "{socket:?}");
}

#[rstest]
fn testExceptionOnNonExistentHost(
    #[values("not-valid", "192.0.2.123", "unix:///invalid-file")] host: &str,
    #[values(
        Some(SocketImplementation::Stream),
        Some(SocketImplementation::Socket),
        Some(SocketImplementation::Fsockopen),
        None
    )]
    implementation: Option<SocketImplementation>,
) {
    let factory = SocketFactory::new(
        host,
        php2rs_pheanstalk_pheanstalk::DEFAULT_PORT,
        implementation,
        Some(Timeout::new(0, 500_000).unwrap()),
        None,
        None,
    );
    let error = factory.create().unwrap_err();
    assert_eq!("Pheanstalk\\Exception\\ConnectionException", error.class());
}
