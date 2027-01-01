//! # Composite::Foundation::Coordinate::Coordinate::Equals: Coordinate::Equals

/// Whether two coordinates share the same path.
pub fn Fn(Coordinate: &super::Struct, Other: &super::Struct) -> bool {
	Coordinate.Body.Segments == Other.Body.Segments
}

use crate::Vocabulary::Predicate::Match::Equals::MatchEquals as Equals;
