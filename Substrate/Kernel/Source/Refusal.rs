//! # Kernel::Refusal: a typed refusal with a stable kind
//!
//! ## Contract
//!
//! - `Kind` names the refusal class: `Missing`, `Invalid`, `Conflict` or
//!   `Unsupported`.
//! - `Refusal` pairs one `Kind` with a non-empty `Detail`; `New(<Kind>,
//!   <Detail>)` MUST keep both unchanged.
//! - `Text()` MUST render `<Kind>: <Detail>` (lowercase kind name, colon,
//!   space).
//! - `Is_Empty()` MUST be true iff `Detail` is empty; callers SHOULD refuse an
//!   empty detail before constructing one.
//!
//! ## Limits
//!
//! - No nested causes, no error codes, no formatting beyond `Kind: Detail`.
//! - No `Display`/`Error` trait implementation; callers format their own line.
//! - No allocation beyond the owned detail string.

/// The class of a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {

	Missing,

	Invalid,

	Conflict,

	Unsupported,
}

impl Kind {

	/// The stable lowercase word for this kind.
	pub fn Name(self) -> &'static str {
		match self {
			Kind::Missing => "missing",

			Kind::Invalid => "invalid",

			Kind::Conflict => "conflict",

			Kind::Unsupported => "unsupported",
		}
	}
}

/// One refusal: a kind and its detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {

	/// The refusal class.
	pub Kind:Kind,

	/// The human detail; may be empty only if a caller constructs it directly.
	pub Detail:String,
}

impl Refusal {

	/// Build one refusal.
	pub fn New(Kind:Kind, Detail:impl Into<String>) -> Self {
		Self { Detail:Detail.into(), Kind }
	}

	/// Whether the detail is empty.
	pub fn Is_Empty(&self) -> bool { self.Detail.is_empty() }

	/// Render the refusal as `<Kind>: <Detail>`.
	pub fn Text(&self) -> String {
		format!("{}: {}", self.Kind.Name(), self.Detail)
	}
}
