//! The ported tests of tests/Integration: they need a beanstalkd at
//! `SERVER_HOST` (port 11300) and, for the Unix classes, at
//! `UNIX_SERVER_HOST` (`unix:///path`).
//!
//! Upstream: none

mod auto_pheanstalk_test;
mod auto_unix_pheanstalk_test;
mod construct_with_connection_object_tests;
mod examples;
mod fsockopen_pheanstalk_test;
mod fsockopen_unix_pheanstalk_test;
mod pheanstalk_test_base;
mod socket_factory_test;
mod socket_pheanstalk_test;
mod socket_unix_pheanstalk_test;
mod stream_pheanstalk_test;
mod stream_unix_pheanstalk_test;
