//! # Composite::Foundation::Coordinate::Coordinate::Starts_With: Coordinate::Starts_With

use super::Struct as Coordinate;
use crate::Vocabulary::Predicate::Match::Prefix::Struct as Prefix;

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
