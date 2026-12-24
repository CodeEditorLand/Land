//! # Composite::Foundation::Coordinate::Coordinate::New: Coordinate::New

use super::Struct as Coordinate;

impl Coordinate {
	/// Build a coordinate from segments.
	pub fn New(Segments:Vec<String>) -> Self { Self { Segments } }
}
