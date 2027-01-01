//! # Pulse::Span::New: build a span row from caller-supplied ticks
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Start>, <End>) -> Struct` MUST build the canonical span
//!   Container row from caller-supplied ticks with the `Pulse::Span` origin.
//!
//! ## Limits
//!
//! - The field list starts empty.

/// Build a span row from caller-supplied ticks.
pub fn Fn(Name: &str, Start: u64, End: u64) -> super::PulseSpan {
	let mut Row = super::SpanKind::Row_Of(
		format!("span/{Name}:{Start}..{End}"),
		super::Body { Name: Name.to_string(), Start, End, Field: Vec::new() },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Pulse::Span"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
