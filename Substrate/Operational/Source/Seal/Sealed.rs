//! # Operational::Seal::Sealed: require stored and computed digests to match
//!
//! ## Contract
//!
//! - `Fn(Subject, ID, Stored, Computed) -> Result<(), String>` MUST delegate to
//!   `Kernel::Identity::Sealed::Fn` and refuse with the named subject/id.
//!
//! ## Limits
//!
//! - Pure delegation; no store reads.

pub fn Fn(
	Subject: &str,

	ID: &str,

	Stored: &str,

	Computed: &str,
) -> Result<(), String> {
	Kernel::Identity::Sealed::Fn(Subject, ID, Stored, Computed)
}
