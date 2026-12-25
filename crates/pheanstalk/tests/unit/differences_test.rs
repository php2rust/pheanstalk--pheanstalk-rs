//! The edges where this port and PHP differ, or where upstream has no test:
//! docs/differences.md names these tests. The PHP results are of PHP 8.3
//! on Linux, recorded on 2026-12-26.
//!
//! Upstream: none

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use php2rs_pheanstalk_pheanstalk::parser::YamlListParser;
use php2rs_pheanstalk_pheanstalk::{
    Error, Pheanstalk, PheanstalkManagerInterface, PheanstalkSubscriberInterface, SocketFactory,
    SocketImplementation, Timeout,
};
use rstest::rstest;

/// The port of a server that reads a command, sends `answer` and keeps the
/// connection open for a second or closes it.
fn server(answer: &'static [u8], close: bool) -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        let (mut client, _) = listener.accept().unwrap();
        let mut command = [0; 256];
        let _ = client.read(&mut command).unwrap();
        client.write_all(answer).unwrap();
        if !close {
            thread::sleep(Duration::from_secs(1));
        }
    });
    port
}

fn client(host: &str, port: u16, implementation: SocketImplementation) -> Pheanstalk {
    Pheanstalk::create_with_factory(Box::new(SocketFactory::new(
        host,
        port,
        Some(implementation),
        Some(Timeout::new(1, 0).unwrap()),
        Some(Timeout::new(0, 200_000).unwrap()),
        None,
    )))
}

/// Upstream's `FileSocket::read()` loops for ever here.
#[rstest]
#[case(SocketImplementation::Stream, true)]
#[case(SocketImplementation::Stream, false)]
#[case(SocketImplementation::Fsockopen, true)]
#[case(SocketImplementation::Fsockopen, false)]
fn a_file_socket_does_not_wait_for_ever_for_missing_data(
    #[case] implementation: SocketImplementation,
    #[case] close: bool,
) {
    let port = server(b"RESERVED 1 100\r\nabc", close);
    let error = client("127.0.0.1", port, implementation)
        .reserve()
        .unwrap_err();
    assert_eq!(Error::connection(0, "Unknown error"), error);
}

/// Upstream's sum is a float, and `new Timeout()` throws a `TypeError`.
#[test]
fn a_timeout_past_the_integer_range_stays_at_its_end() {
    let sum = Timeout::new(i64::MAX, 0)
        .unwrap()
        .add(Some(&Timeout::new(10, 1_500_000).unwrap()));
    assert_eq!([("sec", i64::MAX), ("usec", 500_000)], sum.to_array());
}

/// A text of the server that is not UTF-8 has U+FFFD in place of the bad
/// bytes. The data of a job stays as it is.
#[test]
fn text_is_utf_8_and_job_data_is_bytes() {
    assert_eq!(vec!["a\u{fffd}"], YamlListParser::parse(b"- a\xff"));
    let port = server(b"FOUND 1 2\r\n\xff\xfe\r\n", true);
    let job = client("127.0.0.1", port, SocketImplementation::Socket)
        .peek_ready()
        .unwrap()
        .unwrap();
    assert_eq!(b"\xff\xfe", job.get_data());
}

/// As in PHP: `tcp://` before the host of `fsockopen()`, and a connect
/// timeout of 0 for a server that answers at once.
#[rstest]
#[case("tcp://127.0.0.1", SocketImplementation::Fsockopen)]
#[case("127.0.0.1", SocketImplementation::Fsockopen)]
#[case("127.0.0.1", SocketImplementation::Stream)]
fn a_file_socket_connects_as_php(#[case] host: &str, #[case] implementation: SocketImplementation) {
    let port = server(b"KICKED 3\r\n", true);
    let client = Pheanstalk::create_with_factory(Box::new(SocketFactory::new(
        host,
        port,
        Some(implementation),
        Some(Timeout::new(0, 0).unwrap()),
        None,
        None,
    )));
    assert_eq!(3, client.kick(5).unwrap());
}

/// PHP reads `[::1]` as the address `::1`. A system without IPv6 refuses
/// the connection, but never looks up `[::1]` as a name.
#[test]
fn an_ipv6_address_can_have_brackets() {
    let error = client("[::1]", 1, SocketImplementation::Stream)
        .kick(1)
        .unwrap_err();
    assert_eq!("Pheanstalk\\Exception\\ConnectionException", error.class());
    assert!(!error.message().contains('['), "{}", error.message());
}
