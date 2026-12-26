# Differences from PHP

This is the complete list of the known differences between `php2rs-pheanstalk-pheanstalk` and
`pda/pheanstalk` 8.0.2. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the column "Test" means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-26.
Each difference has an issue in this repository.

| No. | In PHP | In this port | Reason | Test | Issue |
|---|---|---|---|---|---|
| 1 | Each exception is a class. | They are one enum, `Error`. `class()` gives the PHP class name, `message()` the message, and `is_pheanstalk_exception()`, `is_client_exception()` and `is_server_exception()` replace `instanceof` for the base classes. | Rust has no exceptions. | `connection_test.rs`, `put_command_test.rs` | [#3](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/3) |
| 2 | Arguments have default values, for example the priority of `put()`. | The caller gives them. The constants `DEFAULT_PRIORITY`, `DEFAULT_DELAY`, `DEFAULT_TTR` and `DEFAULT_PORT` have upstream's values. | Rust has no default arguments. | Types | [#4](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/4) |
| 3 | A `CommandInterface` has `getCommandLine()` and `interpret()`. | They are two traits, `CommandInterface` and `Interpret`. | Each command has its own result type, and the connection needs only the command line. | Types | [#5](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/5) |
| 4 | `reserveWithTimeout()`, `peekReady()`, `peekDelayed()` and `peekBuried()` of a command give a `Success` object for "no job". | They give `None`. | The type shows that there is no job. | `peek_command_test.rs`, `reserve_with_timeout_command_test.rs` | [#6](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/6) |
| 5 | One request uses one client. | Threads can share a client. The connection is locked for each command, thus a `reserve()` that waits stops the other threads that use the same connection. | A Rust program has threads. Use one client for each worker. | Types | [#7](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/7) |
| 6 | With `StreamSocket` or `FsockopenSocket`, `read()` never ends if the server closes the connection, or is silent, in the middle of the data of a job. | It fails with `Socket error 0: Unknown error`, the error that upstream gives for a failed `getLine()`. | An endless loop is of no use to a program. | `differences_test.rs::a_file_socket_does_not_wait_for_ever_for_missing_data` | [#8](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/8) |
| 7 | `SocketFactory` looks for the PHP functions, and throws `NoImplementationException` if there are none. | It takes `Socket` if the caller names no implementation. The exception exists, but nothing gives it. | The sockets of Rust are always there. | `unit/socket_factory_test.rs::testDetection` | [#9](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/9) |
| 8 | A host of `fsockopen()` can start with `ssl://`, `tls://` or `udp://`. | Only `tcp://` and `unix://` are permitted. The others fail as a host name that does not exist. | beanstalkd has no TLS and no UDP. | `differences_test.rs::a_file_socket_connects_as_php` | [#10](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/10) |
| 9 | Unix sockets work where PHP supports them, thus also on Windows. | They need a Unix system. On Windows they give a `ConnectionException`. | The Rust standard library has no Unix sockets on Windows. beanstalkd does not run on Windows. | None: Windows only | [#11](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/11) |
| 10 | Texts of the server, such as tube names and the error line, are bytes. | They are UTF-8, and a byte that is not valid becomes U+FFFD. The data of a job stays bytes. | Rust strings are UTF-8. beanstalkd permits only ASCII in a tube name. | `differences_test.rs::text_is_utf_8_and_job_data_is_bytes` | [#12](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/12) |
| 11 | The sum of two timeouts that is larger than `PHP_INT_MAX` is a `TypeError`. | The sum stays at the largest integer. | There is no timeout of that length. | `differences_test.rs::a_timeout_past_the_integer_range_stays_at_its_end` | [#13](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/13) |
| 12 | `StreamSocket` and `FsockopenSocket` cannot connect to an IPv6 address without brackets. | Both `[::1]` and `::1` work. | The Rust resolver accepts the address. | `differences_test.rs::an_ipv6_address_can_have_brackets` | [#14](https://github.com/php2rust/pheanstalk--pheanstalk-rs/issues/14) |
