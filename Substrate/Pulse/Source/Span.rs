//! # Pulse::Span: a pure span descriptor
//!
//! ## Contract
//!
//! - `Struct` carries caller-supplied ticks and optional fields; no clock.
//!
//! ## Limits
//!
//! - A pure value; `New`, `Ticks`, `Live` and `Overlaps` live in child
//!   modules.

pub mod Live;

pub mod New;

pub mod Overlaps;

pub mod Ticks;

/// A pure span descriptor: caller-supplied ticks, no clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The span name.
	pub Name:String,

	/// Caller-supplied start tick.
	pub Start:u64,

	/// Caller-supplied end tick.
	pub End:u64,

	/// Optional fields attached to the span.
	pub Field:Vec<(String, String)>,
}
