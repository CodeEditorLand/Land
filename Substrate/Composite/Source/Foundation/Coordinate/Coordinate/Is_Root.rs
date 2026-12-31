//! # Composite::Foundation::Coordinate::Coordinate::Is_Root: Coordinate::Is_Root

impl Coordinate {
	/// Whether the coordinate is the root.
	pub fn Is_Root(&self) -> bool { self.Segments.is_empty() }
}

use super::CoordinateCoordinate as Coordinate;
