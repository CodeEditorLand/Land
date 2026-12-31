//! # Composite::Foundation::Coordinate::Coordinate::Join: Coordinate::Join

impl Coordinate {
	/// A child coordinate with one segment appended.
	pub fn Join(&self, Segment:&str) -> Self {
		let mut Segments = self.Segments.clone();

		Segments.push(Segment.to_string());

		Self { Segments }
	}
}

use super::CoordinateCoordinate as Coordinate;
