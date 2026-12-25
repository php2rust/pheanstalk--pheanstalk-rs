//! JobTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/JobTest.php

use php2rs_pheanstalk_pheanstalk::{Job, JobId, JobIdInterface};

#[test]
fn testConstructor() {
    let job_id = JobId::new("123").unwrap();
    // Upstream's data is random_bytes(132); any 132 bytes do.
    let data: Vec<u8> = (0..132_u8).map(|byte| byte.wrapping_mul(97)).collect();
    let job = Job::new(&job_id, data.clone());
    assert_eq!(job_id.get_id(), job.get_id());
    assert_eq!(data, job.get_data());
}
