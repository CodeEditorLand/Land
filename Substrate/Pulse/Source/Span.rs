//! # Pulse::Span: a pure span Container row
//!
//! ## Contract
//!
//! - `PulseSpan` is the canonical `Carrier::Container<SpanKind>` row: its typed
//!   fields live in `Body` (`Name`, `Start`, `End`, `Field`) and its identity
//!   is `NoticeID`; `New::Fn`, `Ticks::Fn`, `Live::Fn` and `Overlaps::Fn` are
//!   the span operations.
//!
//! ## Limits
//!
//! - A pure value row; no clock.

pub mod Live;

pub mod New;

pub mod Overlaps;

pub mod Ticks;

/// Typed body of one span Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {

	/// The span name.
	pub Name: String,

	/// Caller-supplied start tick.
	pub Start: u64,

	/// Caller-supplied end tick.
	pub End: u64,

	/// Optional fields attached to the span.
	pub Field: Vec<(String, String)>,
}

/// Validates one span row body.
pub fn Validate_Span(Body: &Body) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("span: name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(SpanKind, "Span", Body, Validate_Span);

/// Canonical span Container row alias.
pub type PulseSpan = ::Carrier::Container<SpanKind>;
