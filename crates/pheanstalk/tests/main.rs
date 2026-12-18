//! The ported upstream tests (tests/**/*Test.php), built as one binary:
//! one module per test class.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code: PHPUnit's test names, and a panic is a test failure"
)]

mod integration;
mod unit;
