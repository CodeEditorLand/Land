//! # Hosted::Boundary::Limit: bounds and unknown-field policy for boundary values
//!
//! ## Contract
//!
//! - `Default()` returns the shared default bounds.
//! - `BoundaryLimit` is a plain value; callers override one field with
//!   `BoundaryLimit { MaxDepth: 4, ..Limit::Default() }`.
//! - `UnknownFieldPolicy::Reject` is the default; `Allow` keeps extra fields.
//!
//! ## Limits
//!
//! - Counts are `usize`; callers are trusted to pass normalized bounds.

/// What a record check does with keys outside its allowed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownFieldPolicy {
	/// Refuse an unknown key with `ErrorCode::UnknownField`.
	Reject,

	/// Keep unknown keys for the caller.
	Allow,
}

/// Bounds applied to one boundary value or JSON text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryLimit {
	pub MaxBytes: usize,

	pub MaxDepth: usize,

	pub MaxNodes: usize,

	pub MaxStringLength: usize,

	pub MaxArrayLength: usize,

	pub MaxObjectKeys: usize,

	pub ForbiddenKeys: Vec<String>,

	pub UnknownFields: UnknownFieldPolicy,
}

/// Returns the shared default bounds.
pub fn Default() -> BoundaryLimit {
	BoundaryLimit {
		MaxBytes: 8 * 1024 * 1024,

		MaxDepth: 64,

		MaxNodes: 100_000,

		MaxStringLength: 1024 * 1024,

		MaxArrayLength: 65_536,

		MaxObjectKeys: 4096,

		ForbiddenKeys: vec![
			"__proto__".to_string(),
			"constructor".to_string(),
			"prototype".to_string(),
		],

		UnknownFields: UnknownFieldPolicy::Reject,
	}
}
