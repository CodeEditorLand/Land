//! # Composite::Foundation::Coordinate::Coordinate::Is_Empty: Coordinate::Is_Empty

impl Coordinate {
	/// Whether the coordinate addresses nothing.
	pub fn Is_Empty(&self) -> bool { self.Segments.is_empty() }
}

use super::CoordinateCoordinate as Coordinate;
