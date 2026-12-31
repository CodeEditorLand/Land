//! # Composite::Foundation::Coordinate::Coordinate::Starts_With: Coordinate::Starts_With

impl Coordinate {
	/// Whether this coordinate begins with every segment of a prefix.
	pub fn Starts_With(&self, Head:&Coordinate) -> bool {
		self.Segments.len() >= Head.Segments.len()
			&& Head
				.Segments
				.iter()
				.zip(self.Segments.iter())
				.all(|(Left, Right)| Left == Right)
	}
}

use super::CoordinateCoordinate as Coordinate;
use crate::Vocabulary::Predicate::Match::Prefix::MatchPrefix as Prefix;
