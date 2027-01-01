//! # Composite::Foundation::Coordinate::Coordinate::Starts_With: Coordinate::Starts_With

/// Whether this coordinate begins with every segment of a prefix.
pub fn Fn(Coordinate:&super::Struct, Head:&super::Struct) -> bool {

	Coordinate.Body.Segments.len() >= Head.Body.Segments.len()

		&& Head
			.Body
			.Segments
			.iter()
			.zip(Coordinate.Body.Segments.iter())
			.all(|(Left, Right)| Left == Right)
}

use crate::Vocabulary::Predicate::Match::Prefix::MatchPrefix as Prefix;
