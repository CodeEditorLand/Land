//! # Composite::Foundation::Coordinate::Coordinate::Validate: Coordinate::Validate

impl Coordinate {
	/// Check that no segment is empty or contains a slash or line break.
	pub fn Validate(&self) -> Result<(), String> {
		for Segment in &self.Segments {
			if Segment.is_empty() {
				return Err(String::from(
					"materia coordinate has an empty segment",
				));
			}

			if Segment.contains('/') {
				return Err(format!(
					"materia coordinate segment `{Segment}` contains a \
					 slash"
				));
			}

			if !Evidential::Field::Single_Line::Fn(Segment) {
				return Err(format!(
					"materia coordinate segment `{Segment}` contains a \
					 line break or tab"
				));
			}
		}

		Ok(())
	}
}

use super::CoordinateCoordinate as Coordinate;
use crate::Vocabulary::Catalogue::Validate::Fn as Validate;
