//! # Composite::Foundation::Coordinate::Coordinate::Equals: Coordinate::Equals

impl Coordinate {
	/// Whether two coordinates share the same path.
	pub fn Equals(&self, Other:&Coordinate) -> bool {
		self.Segments == Other.Segments
	}
}

use super::CoordinateCoordinate as Coordinate;
use crate::Vocabulary::Predicate::Match::Equals::MatchEquals as Equals;
