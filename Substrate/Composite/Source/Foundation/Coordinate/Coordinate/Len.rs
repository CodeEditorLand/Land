//! # Composite::Foundation::Coordinate::Coordinate::Len: Coordinate::Len

use super::Struct as Coordinate;

impl Coordinate {
	/// Number of path segments.
	pub fn Len(&self) -> usize { self.Segments.len() }
}
