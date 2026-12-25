//! YamlDictionaryParserTest.php.
//!
//! Upstream: pda/pheanstalk tests/Unit/Parser/YamlDictionaryParserTest.php

use php2rs_pheanstalk_pheanstalk::parser::{Dictionary, YamlDictionaryParser, YamlValue};
use rstest::rstest;

fn dictionary(entries: &[(&str, YamlValue)]) -> Dictionary {
    entries.iter().cloned().collect()
}

#[rstest]
#[case::d0("---\n  a: def\n  b: 15", dictionary(&[("a", "def".into()), ("b", 15.into())]))]
#[case::d1("---\n  a: def\n  b: 15", dictionary(&[("a", "def".into()), ("b", 15.into())]))]
#[case::d2("---\n  a:     def\n  b: 15", dictionary(&[("a", "def".into()), ("b", 15.into())]))]
#[case::d3("---\n  a: \"    def\"\n  b: 15", dictionary(&[("a", "    def".into()), ("b", 15.into())]))]
// Special cases: some keys are not quoted, but will be in the future
// (https://github.com/beanstalkd/beanstalkd/issues/610).
#[case::d4("---\n  os: test123\n  b: 15", dictionary(&[("os", "test123".into()), ("b", 15.into())]))]
#[case::d5("---\n  os: \"test123\"\n  b: 15", dictionary(&[("os", "test123".into()), ("b", 15.into())]))]
// Floats.
#[case::d6("---\n  a: \"    def\"\n  b: 1.5", dictionary(&[("a", "    def".into()), ("b", 1.5.into())]))]
// Booleans.
#[case::d7("---\n  a: true\n  b: false", dictionary(&[("a", true.into()), ("b", false.into())]))]
fn testParse(#[case] raw_data: &str, #[case] expected: Dictionary) {
    assert_eq!(expected, YamlDictionaryParser::parse(raw_data.as_bytes()));
}
