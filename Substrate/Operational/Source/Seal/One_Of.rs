//! # Operational::Seal::One_Of: require a value from an allowed set
//!
//! ## Contract
//!
//! - `Fn(Subject, ID, Field, Value, Allowed) -> Result<(), String>` MUST
//!   delegate to `Kernel::Identity::OneOf::Fn` and refuse with the named
//!   subject/id/field.
//!
//! ## Limits
//!
//! - Pure delegation; no store reads.

pub fn Fn(
	Subject: &str,

	ID: &str,

	Field: &str,

	Value: &str,

	Allowed: &[&str],
) -> Result<(), String> {
	Kernel::Identity::OneOf::Fn(Subject, ID, Field, Value, Allowed)
}
