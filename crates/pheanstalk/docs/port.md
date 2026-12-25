# Pheanstalk

A port of `pda/pheanstalk` 8.0.2 (`e915a4ca`), the PHP client of the
beanstalkd work queue. MIT; source and tests copyright Paul Annesley and the
Pheanstalk contributors. Unofficial, not affiliated with or endorsed by the
Pheanstalk project.

```rust,no_run
use php2rs_pheanstalk_pheanstalk::{
    DEFAULT_DELAY, DEFAULT_PORT, DEFAULT_PRIORITY, DEFAULT_TTR, Pheanstalk,
    PheanstalkPublisherInterface, PheanstalkSubscriberInterface, TubeName,
};

let client = Pheanstalk::create("127.0.0.1", DEFAULT_PORT, None, None);
client.use_tube(&TubeName::new("mails")?)?;
client.put(b"a job", DEFAULT_PRIORITY, DEFAULT_DELAY, DEFAULT_TTR)?;
client.watch(&TubeName::new("mails")?)?;
let job = client.reserve()?;
client.delete(&job)?;
# Ok::<(), php2rs_pheanstalk_pheanstalk::Error>(())
```

| Contract | Source | Evidence |
|---|---|---|
| `Pheanstalk`, `PheanstalkManager`, `PheanstalkPublisher`, `PheanstalkSubscriber` | `src/Pheanstalk*.php`, `src/StaticFactoryTrait.php` | the eight integration test classes, against a beanstalkd server |
| `Connection`, `SocketFactory` | `src/Connection.php`, `src/SocketFactory.php` | ConnectionTest, both SocketFactoryTest classes |
| `SocketSocket`, `StreamSocket`, `FsockopenSocket`, for TCP and Unix sockets | `src/Socket/` | the integration tests; `tests/unit/differences_test.rs` |
| every command and its answers | `src/Command/` | `tests/unit/command/` |
| the value objects and the YAML readers | `src/Values/`, `src/Parser/` | `tests/unit/values/`, `tests/unit/parser/` |
| the exceptions, as one `Error` | `src/Exception/` | through all the tests |

Upstream has 387 tests (each class with its inherited tests). 363 are ported.
The other 24 check by reflection that a PHP test class has a method.

The differences from PHP, with their reasons and tests, are in
[differences.md](differences.md).
