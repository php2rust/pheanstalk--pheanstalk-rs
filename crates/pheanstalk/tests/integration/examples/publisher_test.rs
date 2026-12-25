//! PublisherTest.php: the publisher example.
//!
//! Upstream: pda/pheanstalk tests/Integration/Examples/PublisherTest.php

use php2rs_pheanstalk_pheanstalk::{
    DEFAULT_DELAY, DEFAULT_PORT, DEFAULT_PRIORITY, DEFAULT_TTR, PheanstalkPublisher,
    PheanstalkPublisherInterface, TubeName,
};

use super::super::pheanstalk_test_base::{host, set_up};

#[test]
fn testPublishJob() {
    let Some(server_host) = host(false) else {
        return;
    };
    // The server is shared with the other classes.
    let _subject = set_up(
        |host| php2rs_pheanstalk_pheanstalk::Pheanstalk::create(host, DEFAULT_PORT, None, None),
        false,
    );
    let pheanstalk = PheanstalkPublisher::create(&server_host, DEFAULT_PORT, None, None);
    // Queue a job.
    pheanstalk
        .use_tube(&TubeName::new("tube1").unwrap())
        .unwrap();
    pheanstalk
        .put(
            b"job payload goes here\n",
            DEFAULT_PRIORITY,
            DEFAULT_DELAY,
            DEFAULT_TTR,
        )
        .unwrap();
}
