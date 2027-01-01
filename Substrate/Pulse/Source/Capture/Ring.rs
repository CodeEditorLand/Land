//! # Pulse::Capture::Ring: a bounded ring of captured records
//!
//! ## Contract
//!
//! - `CaptureRing` is the canonical `Carrier::Container<CaptureRingKind>` row:
//!   its typed fields `Capacity`, `Entries` and `Dropped` live in `Body`;
//!   `New::Fn` builds one bounded ring, `Push::Fn` bounds it and the child `Fn`
//!   operations read and drain it.
//!
//! ## Limits
//!
//! - In-process only; not durable storage.

pub mod Capacity;

pub mod Drain;

pub mod Dropped_Count;

pub mod ImplCapture;

pub mod Is_Empty;

pub mod Last;

pub mod Len;

pub mod Matching;

pub mod New;

pub mod Push;

/// Typed body of one bounded capture-ring Container row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
	/// Maximum entries retained.
	pub Capacity: usize,

	/// Retained entries, oldest first.
	pub Entries: VecDeque<crate::Record::Entry::Struct>,

	/// Entries dropped because the ring was full.
	pub Dropped: usize,
}

/// Validates one bounded capture-ring row body.
pub fn Validate_Capture_Ring(Body: &Body) -> Result<(), String> {
	if Body.Entries.len() > Body.Capacity {
		return Err(String::from(
			"capture-ring: retained entries cannot exceed capacity",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	CaptureRingKind,
	"CaptureRing",
	Body,
	Validate_Capture_Ring
);

/// Canonical bounded capture-ring Container row alias.
pub type CaptureRing = ::Carrier::Container<CaptureRingKind>;

use std::collections::VecDeque;
