//! # Composite::Foundation::Coordinate::Coordinate: one coordinate as a canonical Container row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<CoordinateKind>` row: its
//!   typed `Segments` live in `Body` and its identity is `NoticeID`.
//! - `Parse::Fn` splits on `/` and drops empty segments; `Validate::Fn` refuses
//!   an empty or non-canonical segment; `Digest::Fn` hashes the canonical text.
//!
//! ## Limits
//!
//! - A pure value row; no I/O.

pub mod Depth;

pub mod Digest;

pub mod Equals;

pub mod Is_Empty;

pub mod Is_Root;

pub mod Join;

pub mod Len;

pub mod New;

pub mod Parent;

pub mod Parse;

pub mod Starts_With;

pub mod Text;

pub mod Validate;

/// Typed body of one coordinate Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// Path segments from the root to the addressed material.
	pub Segments: Vec<String>,
}

/// Validates one coordinate row body.
pub fn Validate_Coordinate(Body: &Body) -> Result<(), String> {
	for Segment in &Body.Segments {
		if Segment.is_empty() {
			return Err(String::from(
				"materia coordinate has an empty segment",
			));
		}

		if Segment.contains('/') {
			return Err(format!(
				"materia coordinate segment `{Segment}` contains a slash"
			));
		}

		if !Evidential::Field::Single_Line::Fn(Segment) {
			return Err(format!(
				"materia coordinate segment `{Segment}` contains a line break or tab"
			));
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	CoordinateKind,
	"Coordinate",
	Body,
	Validate_Coordinate
);

/// Canonical coordinate Container row alias.
pub type Struct = ::Carrier::Container<CoordinateKind>;
