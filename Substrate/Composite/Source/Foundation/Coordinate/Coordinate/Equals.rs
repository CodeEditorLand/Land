//! # Composite::Foundation::Coordinate::Coordinate::Equals: Coordinate::Equals

use super::Struct as Coordinate;
use crate::Vocabulary::Predicate::Match::Equals::Struct as Equals;

impl Coordinate {
	/// Whether two coordinates share the same path.
	pub fn Equals(&self, Other:&Coordinate) -> bool {
		self.Segments == Other.Segments
	}
}
