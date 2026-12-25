//! JobIdTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Values/JobIdTest.php

use php2rs_pheanstalk_pheanstalk::values::job::JobIdValue;
use php2rs_pheanstalk_pheanstalk::{JobId, JobIdInterface};
use rstest::rstest;

#[rstest]
#[case::d0(JobIdValue::Str("123"), "123")]
#[case::d1(JobIdValue::Int(123), "123")]
fn testConstructor(#[case] value: JobIdValue<'static>, #[case] expected: &str) {
    let job_id = JobId::new(value).unwrap();
    assert_eq!(expected, job_id.get_id());
    let nested = JobId::new(&job_id).unwrap();
    assert_eq!(job_id.get_id(), nested.get_id());
}

#[rstest]
#[case::d0(JobIdValue::Str("ab"))]
#[case::d1(JobIdValue::Str("123ab"))]
#[case::d2(JobIdValue::Str("ab123"))]
#[case::d3(JobIdValue::Int(-15))]
fn testConstructorException(#[case] value: JobIdValue<'static>) {
    assert_eq!(
        "InvalidArgumentException",
        JobId::new(value).unwrap_err().class()
    );
}
