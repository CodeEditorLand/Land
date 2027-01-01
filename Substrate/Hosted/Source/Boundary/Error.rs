//! # Hosted::Boundary::Error: typed boundary failure with a stable code and value path
//!
//! ## Contract
//!
//! - `BoundaryError { Code, Path, Message }` is the one error shape returned by
//!   every `Hosted::Boundary` leaf.
//! - `ErrorCode` is the stable machine-readable token; `Display` renders
//!   `<Path>: <Message>`.
//! - `New(Code, Path, Message)` constructs one error.
//!
//! ## Limits
//!
//! - No taxonomy registry lookup: callers map `ErrorCode` onto their own
//!   diagnostic vocabulary at the edge.

/// Stable machine-readable boundary failure codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
	InvalidType,

	MissingField,

	UnknownField,

	ForbiddenKey,

	DepthExceeded,

	SizeExceeded,

	NodeCountExceeded,

	MalformedJSON,

	NotSerializable,
}

/// One typed boundary failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryError {
	pub Code: ErrorCode,

	pub Path: String,

	pub Message: String,
}

impl BoundaryError {
	/// Builds one typed failure at `Path`.
	pub fn New(
		Code: ErrorCode,

		Path: impl Into<String>,

		Message: impl Into<String>,
	) -> Self {
		BoundaryError { Code, Path: Path.into(), Message: Message.into() }
	}

	/// Maps this failure onto the shared `Hosted::ErrorTaxonomy` serialization
	/// row.
	///
	/// Frame decoders that want the transport row may remap `MalformedJSON` to
	/// `common.transport.invalid-frame` at their own edge.
	pub fn Taxonomy_Code(&self) -> &'static str {
		"common.serialization.failed"
	}
}

impl std::fmt::Display for BoundaryError {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}: {}", self.Path, self.Message)
	}
}

impl std::error::Error for BoundaryError {}
