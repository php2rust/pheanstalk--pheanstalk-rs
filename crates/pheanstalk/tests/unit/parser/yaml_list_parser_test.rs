//! YamlListParserTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Parser/YamlListParserTest.php

use php2rs_pheanstalk_pheanstalk::parser::YamlListParser;
use rstest::rstest;

#[rstest]
#[case::d0("---\n- a\n- b", &["a", "b"])]
fn testParse(#[case] raw_data: &str, #[case] expected: &[&str]) {
    assert_eq!(
        expected,
        YamlListParser::parse(raw_data.as_bytes()).as_slice()
    );
}
