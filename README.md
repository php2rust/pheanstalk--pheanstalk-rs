# pheanstalk--pheanstalk-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [pda/pheanstalk](https://github.com/pheanstalk/pheanstalk) v8.0.2, the PHP client of the [beanstalkd](https://beanstalkd.github.io/) work queue: the clients (`Pheanstalk` and the focused `PheanstalkManager`, `PheanstalkPublisher` and `PheanstalkSubscriber`), the connection, every command, the value objects, the YAML readers and the three socket implementations (ext-sockets, `stream_socket_client()` and `fsockopen()`, here over socket2 and the standard library), for TCP and Unix sockets. The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| pda/pheanstalk | 387 | 363 | 24 | 0 |
| **Total** | 387 | 363 | 24 | 0 |

The 24 n/a tests are `testSupportedResponseIsTested`, which checks with PHP reflection that each command test class has a `testInterpret<Case>` method.

## Contract notes

- Upstream's exceptions are one `Error` enum: `class()` gives the PHP class, `message()` the message, and `is_pheanstalk_exception()`, `is_client_exception()` and `is_server_exception()` the base classes.
- The client interfaces take `&self`: the clients of one `Pheanstalk` share its `Connection`, which locks its socket. Upstream's default arguments are the `DEFAULT_*` constants, passed explicitly.
- `Success` answers of `peekReady()`/`peekDelayed()`/`peekBuried()` and `reserveWithTimeout()` are `None`.
- A file socket (`StreamSocket`, `FsockopenSocket`) that reaches the end of the stream or times out while reading data fails with `Socket error 0: Unknown error`; upstream's `read()` loops for ever there.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings`, `cargo test --workspace --all-features`, the
script tests and the sources, parity and classes checks. It reuses
`dev_check.py full`. Every check runs even after a failure; the failures
are listed at the end.

The integration tests need a beanstalkd server: set `SERVER_HOST` (port
11300) and, for the Unix socket classes, `UNIX_SERVER_HOST`
(`unix:///path/to/socket`). Each test drains every tube first. Without
them the tests return early. For example:

```sh
beanstalkd -l 127.0.0.1 -p 11300 &
beanstalkd -l unix:/tmp/beanstalkd.sock &
SERVER_HOST=127.0.0.1 UNIX_SERVER_HOST=unix:///tmp/beanstalkd.sock cargo test
```

`testConnectTimeout` needs a network where `240.0.0.1` does not answer.

Not affiliated with or endorsed by the Pheanstalk project. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.
