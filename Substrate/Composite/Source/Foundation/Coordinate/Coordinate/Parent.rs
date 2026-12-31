//! # Composite::Foundation::Coordinate::Coordinate::Parent: Coordinate::Parent

impl Coordinate {
	/// The parent coordinate, or `None` for the root.
	pub fn Parent(&self) -> Option<Self> {
		if self.Segments.len() <= 1 {
			return None;
		}

		Some(Self {
			Segments:self.Segments[..self.Segments.len() - 1].to_vec(),
		})
	}
}

use super::CoordinateCoordinate as Coordinate;
