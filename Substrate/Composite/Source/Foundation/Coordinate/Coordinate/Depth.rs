//! # Composite::Foundation::Coordinate::Coordinate::Depth: Coordinate::Depth

use super::Struct as Coordinate;

impl Coordinate {
	/// Number of segments.
	pub fn Depth(&self) -> usize { self.Segments.len() }
}
