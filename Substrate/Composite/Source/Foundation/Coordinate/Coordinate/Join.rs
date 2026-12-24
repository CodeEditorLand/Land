//! # Composite::Foundation::Coordinate::Coordinate::Join: Coordinate::Join

use super::Struct as Coordinate;

impl Coordinate {
	/// A child coordinate with one segment appended.
	pub fn Join(&self, Segment:&str) -> Self {
		let mut Segments = self.Segments.clone();

		Segments.push(Segment.to_string());

		Self { Segments }
	}
}
