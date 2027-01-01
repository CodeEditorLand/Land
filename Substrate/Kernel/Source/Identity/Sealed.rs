//! # Kernel::Identity::Sealed: verify a self-sealing row
//!
//! ## Contract
//!
//! - `Fn(<Subject>, <ID>, <Stored>, <Computed>)`: MUST refuse `` `<Subject>`
//!   `<ID>` digest `<Stored>` != computed `<Computed>` `` when `<Stored> !=
//!   <Computed>`.
//!
//! ## Limits
//!
//! - Compares hex text; no constant-time comparison.

/// Verify a self-sealing row: the stored digest equals the computed one.
pub fn Fn(
	Subject: &str,

	ID: &str,

	Stored: &str,

	Computed: &str,
) -> Result<(), String> {
	if Stored == Computed {
		return Ok(());
	}

	Err(format!("{Subject} `{ID}` digest `{Stored}` != computed `{Computed}`"))
}
