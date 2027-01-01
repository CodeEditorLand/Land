//! # Kernel::Identity::Canonical: fold text into one line
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: tabs, newlines and carriage returns become
//!   spaces.
//!
//! ## Limits
//!
//! - Delegates to `Evidential::Field::Clean::Fn`.

/// Fold text into one canonical line: tabs, newlines and carriage returns
/// become spaces.
pub fn Fn(Value: &str) -> String { Evidential::Field::Clean::Fn(Value) }
