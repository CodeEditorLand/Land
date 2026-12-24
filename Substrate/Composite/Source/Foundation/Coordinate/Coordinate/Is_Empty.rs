//! # Composite::Foundation::Coordinate::Coordinate::Is_Empty: Coordinate::Is_Empty

use super::Struct as Coordinate;

impl Coordinate {
	/// Whether the coordinate addresses nothing.
	pub fn Is_Empty(&self) -> bool { self.Segments.is_empty() }
}
