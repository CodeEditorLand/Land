//! # Operational::Seal::Require: require present values
//!
//! ## Contract
//!
//! - `Fn(Subject, Values) -> Result<(), String>` MUST delegate to
//!   `Kernel::Identity::Require::Fn` and refuse with the named subject.
//!
//! ## Limits
//!
//! - Pure delegation; no store reads.

pub fn Fn(Subject: &str, Values: &[(&str, &str)]) -> Result<(), String> {
	Kernel::Identity::Require::Fn(Subject, Values)
}
