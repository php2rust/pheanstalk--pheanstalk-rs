//! `Timeout`: seconds and microseconds, both at least 0.
//!
//! Upstream: pda/pheanstalk src/Values/Timeout.php

use std::time::Duration;

use crate::exception::{Error, Result};

/// `Timeout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeout {
    seconds: i64,
    micro_seconds: i64,
}

impl Timeout {
    /// `new Timeout($seconds, $microSeconds)`.
    pub fn new(seconds: i64, micro_seconds: i64) -> Result<Self> {
        if seconds < 0 {
            return Err(Error::InvalidArgument(
                "seconds value must be >= 0".to_owned(),
            ));
        }
        if micro_seconds < 0 {
            return Err(Error::InvalidArgument(
                "microSeconds value must be >= 0".to_owned(),
            ));
        }
        Ok(Self {
            seconds,
            micro_seconds,
        })
    }

    /// `new Timeout($seconds)` for a known non-negative value.
    #[must_use]
    pub const fn seconds_only(seconds: u32) -> Self {
        Self {
            seconds: seconds as i64,
            micro_seconds: 0,
        }
    }

    /// `$seconds`.
    #[must_use]
    pub const fn seconds(&self) -> i64 {
        self.seconds
    }

    /// `$microSeconds`.
    #[must_use]
    pub const fn micro_seconds(&self) -> i64 {
        self.micro_seconds
    }

    /// `toArray()`: `['sec' => ..., 'usec' => ...]`.
    #[must_use]
    pub const fn to_array(self) -> [(&'static str, i64); 2] {
        [("sec", self.seconds), ("usec", self.micro_seconds)]
    }

    /// `add()`: the sum, carrying whole seconds out of the microseconds.
    /// A sum past `PHP_INT_MAX` stays there; upstream's is a `\TypeError`
    /// (PHP's sum is then a float).
    #[must_use]
    pub const fn add(&self, other: Option<&Self>) -> Self {
        match other {
            None => *self,
            Some(other) => {
                let micro_seconds = other.micro_seconds.saturating_add(self.micro_seconds);
                Self {
                    seconds: other
                        .seconds
                        .saturating_add(self.seconds)
                        .saturating_add(micro_seconds / 1_000_000),
                    micro_seconds: micro_seconds % 1_000_000,
                }
            }
        }
    }

    /// `toFloat()`.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "PHP's int to float")]
    pub fn to_float(self) -> f64 {
        self.seconds as f64 + (self.micro_seconds as f64 / 1_000_000.0)
    }

    /// The timeout as a [`Duration`] (microseconds past a second carry).
    #[must_use]
    pub fn to_duration(self) -> Duration {
        let seconds = u64::try_from(self.seconds).unwrap_or(0);
        let micro_seconds = u64::try_from(self.micro_seconds).unwrap_or(0);
        Duration::from_secs(seconds).saturating_add(Duration::from_micros(micro_seconds))
    }

    /// Whether both parts are 0.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.seconds == 0 && self.micro_seconds == 0
    }
}
