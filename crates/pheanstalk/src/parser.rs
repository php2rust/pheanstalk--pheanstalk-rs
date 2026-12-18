//! The two YAML readers of beanstalkd's answers: the dictionary of the
//! `stats` commands and the list of the `list-tubes` commands.
//!
//! A dictionary is a PHP array with string keys; here it is
//! [`Dictionary`], which keeps the order and replaces a repeated key in
//! place, as an array does. Its values are the four PHP types the parser
//! casts to ([`YamlValue`]).
//!
//! Upstream: pda/pheanstalk src/Parser/YamlDictionaryParser.php src/Parser/YamlListParser.php

use std::sync::LazyLock;

use regex::bytes::Regex;

/// A value of the dictionary: what `YamlDictionaryParser::cast()` returns.
#[derive(Clone, Debug, PartialEq)]
pub enum YamlValue {
    /// `true` or `false`.
    Bool(bool),
    /// A number that is not only digits.
    Float(f64),
    /// Only digits.
    Int(i64),
    /// Everything else (quotes taken off).
    String(String),
}

impl YamlValue {
    /// PHP's `get_debug_type()` of the value.
    #[must_use]
    pub const fn debug_type(&self) -> &'static str {
        match self {
            Self::Bool(_) => "bool",
            Self::Float(_) => "float",
            Self::Int(_) => "int",
            Self::String(_) => "string",
        }
    }

    /// PHP's `(int)` cast of the value.
    #[must_use]
    pub fn to_int(&self) -> i64 {
        match self {
            Self::Bool(value) => i64::from(*value),
            Self::Float(value) => float_to_int(*value),
            Self::Int(value) => *value,
            Self::String(value) => string_to_int(value),
        }
    }
}

impl From<i64> for YamlValue {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<f64> for YamlValue {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<bool> for YamlValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<&str> for YamlValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

/// An ordered dictionary with string keys (a PHP array).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dictionary {
    entries: Vec<(String, YamlValue)>,
}

impl Dictionary {
    /// An empty dictionary.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// `$array[$key] = $value`: a new key goes last, a known one keeps its
    /// place.
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<YamlValue>) {
        let key = key.into();
        let value = value.into();
        if let Some(entry) = self.entries.iter_mut().find(|(known, _)| *known == key) {
            entry.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }

    /// `unset($array[$key])`.
    pub fn remove(&mut self, key: &str) {
        self.entries.retain(|(known, _)| known != key);
    }

    /// `$array[$key] ?? null`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&YamlValue> {
        self.entries
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value)
    }

    /// The keys and values, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &YamlValue)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    /// `array_keys()`.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }

    /// `count()`.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// `[] === $array`.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<K: Into<String>, V: Into<YamlValue>> FromIterator<(K, V)> for Dictionary {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut dictionary = Self::new();
        for (key, value) in iter {
            dictionary.insert(key, value);
        }
        dictionary
    }
}

/// `'#(\S+):\s*(.*)#'`, with PCRE's ASCII `\s` (space, `\t`, `\n`, VT,
/// `\f`, `\r`) and `.` not matching `\n`.
static LINE: LazyLock<Regex> = LazyLock::new(|| {
    #[expect(clippy::unwrap_used, reason = "a constant pattern")]
    Regex::new(r"(?-u)([^\t\n\x0B\x0C\r ]+):[\t\n\x0B\x0C\r ]*(.*)").unwrap()
});

/// `YamlDictionaryParser`.
#[derive(Clone, Copy, Debug, Default)]
pub struct YamlDictionaryParser;

impl YamlDictionaryParser {
    /// `parse()`: one entry for each line with a `key: value`.
    #[must_use]
    pub fn parse(data: &[u8]) -> Dictionary {
        let mut dictionary = Dictionary::new();
        for line in data.split(|byte| *byte == b'\n') {
            if let Some(captures) = LINE.captures(line) {
                let key = String::from_utf8_lossy(&captures[1]).into_owned();
                let value = String::from_utf8_lossy(&captures[2]).into_owned();
                let cast = Self::cast(&value, &key);
                dictionary.insert(key, cast);
            }
        }
        dictionary
    }

    fn cast(value: &str, key: &str) -> YamlValue {
        if ["hostname", "os", "tube", "name", "platform"].contains(&key) {
            // We still check if it's quoted so that when the fixes are
            // applied to beanstalkd our code still works.
            return YamlValue::String(unquote(value).unwrap_or(value).to_owned());
        }
        if let Some(unquoted) = unquote(value) {
            return YamlValue::String(unquoted.to_owned());
        }
        if is_digits(value) {
            YamlValue::Int(string_to_int(value))
        } else if let Some(number) = numeric(value) {
            YamlValue::Float(number)
        } else if value == "true" || value == "false" {
            YamlValue::Bool(value == "true")
        } else {
            YamlValue::String(value.trim_matches(PHP_TRIM).to_owned())
        }
    }
}

/// `YamlListParser`.
#[derive(Clone, Copy, Debug, Default)]
pub struct YamlListParser;

impl YamlListParser {
    /// `parse()`: the items of the lines that start with `- `.
    #[must_use]
    pub fn parse(data: &[u8]) -> Vec<String> {
        data.split(|byte| *byte == b'\n')
            .map(|line| String::from_utf8_lossy(line).into_owned())
            .filter_map(|line| {
                line.trim_matches(PHP_TRIM)
                    .strip_prefix("- ")
                    .map(str::to_owned)
            })
            .collect()
    }
}

/// The characters PHP's `trim()` takes off by default.
pub(crate) const PHP_TRIM: &[char] = &[' ', '\t', '\n', '\r', '\0', '\x0B'];

/// `preg_match('/^".*"$/', $value)` then `substr($value, 1, -1)`.
fn unquote(value: &str) -> Option<&str> {
    // `$` also matches before a final "\n", which a line cannot hold.
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        Some(&value[1..value.len() - 1])
    } else {
        None
    }
}

/// `preg_match('/^\d+$/', $value)`, and `ctype_digit()`.
pub(crate) fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// PHP's whitespace for numeric strings (`" \t\n\r\v\f"`).
const NUMERIC_SPACE: &[char] = &[' ', '\t', '\n', '\r', '\x0B', '\x0C'];

/// `is_numeric()` for a decimal string, with its value.
fn numeric(value: &str) -> Option<f64> {
    let body = value
        .trim_start_matches(NUMERIC_SPACE)
        .trim_end_matches(NUMERIC_SPACE);
    let (prefix, rest) = numeric_prefix(body);
    if prefix.is_empty() || !rest.is_empty() {
        return None;
    }
    prefix.parse().ok()
}

/// The longest leading decimal number of `text` and what follows it.
fn numeric_prefix(text: &str) -> (&str, &str) {
    let bytes = text.as_bytes();
    let mut end = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let digits_start = end;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    let mut digits = end - digits_start;
    if bytes.get(end) == Some(&b'.') {
        let mut fraction = end + 1;
        while bytes.get(fraction).is_some_and(u8::is_ascii_digit) {
            fraction += 1;
        }
        if digits > 0 || fraction > end + 1 {
            digits += fraction - end - 1;
            end = fraction;
        }
    }
    if digits == 0 {
        return ("", text);
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let mut exponent = end + 1;
        if matches!(bytes.get(exponent), Some(b'+' | b'-')) {
            exponent += 1;
        }
        let exponent_digits = exponent;
        while bytes.get(exponent).is_some_and(u8::is_ascii_digit) {
            exponent += 1;
        }
        if exponent > exponent_digits {
            end = exponent;
        }
    }
    text.split_at(end)
}

/// PHP's `(int)` of a float: truncation (saturating here).
#[expect(clippy::cast_possible_truncation, reason = "PHP's (int) truncates")]
pub(crate) const fn float_to_int(value: f64) -> i64 {
    if value.is_nan() { 0 } else { value as i64 }
}

/// PHP's `(int)` of a string: its leading number, else 0.
pub(crate) fn string_to_int(value: &str) -> i64 {
    let (prefix, _) = numeric_prefix(value.trim_start_matches(NUMERIC_SPACE));
    if prefix.is_empty() {
        return 0;
    }
    if prefix
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'+' || byte == b'-')
    {
        // An integer string past the int range saturates, as PHP's does.
        prefix.parse::<i64>().unwrap_or_else(|_| {
            if prefix.starts_with('-') {
                i64::MIN
            } else {
                i64::MAX
            }
        })
    } else {
        prefix.parse::<f64>().map_or(0, float_to_int)
    }
}
