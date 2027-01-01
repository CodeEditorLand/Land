//! # Pulse::Capture::Ring::New: build a bounded ring row
//!
//! ## Contract
//!
//! - `Fn(<Capacity>) -> Struct` MUST build the canonical ring row with a fixed
//!   capacity (at least one).
//!
//! ## Limits
//!
//! - A zero capacity is raised to one.

/// Build a ring row with a fixed capacity (at least one).
pub fn Fn(Capacity: usize) -> super::CaptureRing {
	let Capacity = Capacity.max(1);

	let mut Row = super::CaptureRingKind::Row_Of(
		String::from("pulse/capture/ring"),
		super::Body {
			Capacity,

			Dropped: 0,

			Entries: std::collections::VecDeque::with_capacity(Capacity),
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Pulse::Capture"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
