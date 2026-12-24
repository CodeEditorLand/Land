//! # Composite::Foundation::Coordinate::Coordinate::Is_Root: Coordinate::Is_Root

use super::Struct as Coordinate;

impl Coordinate {
	/// Whether the coordinate is the root.
	pub fn Is_Root(&self) -> bool { self.Segments.is_empty() }
}
