//! # Kernel::Refusal: a typed refusal with a stable kind
//!
//! ## Contract
//!
//! - `Kind::RefusalKindEnum` names the refusal class: `Missing`, `Invalid`,
//!   `Conflict` or `Unsupported`.
//! - `KernelRefusal` pairs one `Kind::RefusalKindEnum` with a non-empty
//!   `Detail`; `New::Fn(<Kind>, <Detail>)` MUST keep both unchanged.
//! - `Text::Fn()` MUST render `<Kind>: <Detail>` (lowercase kind name, colon,
//!   space).
//! - `IsEmpty::Fn()` MUST be true iff `Detail` is empty; callers SHOULD refuse
//!   an empty detail before constructing one.
//!
//! ## Limits
//!
//! - No nested causes, no error codes, no formatting beyond `Kind: Detail`.
//! - No `Display`/`Error` trait implementation; callers format their own line.
//! - No allocation beyond the owned detail string.
//!
//! Schema index: this file holds `Refusal::KernelRefusal` and declares its
//! children.

pub mod IsEmpty;

pub mod Kind;

pub mod New;

pub mod Text;

/// One refusal: a kind and its detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelRefusal {
	/// The refusal class.
	pub Kind: Kind::RefusalKindEnum,

	/// The human detail; may be empty only if a caller constructs it directly.
	pub Detail: String,
}
