//! # Composite::Foundation::Coordinate::Coordinate::Text: Coordinate::Text

impl Coordinate {
	/// Render the coordinate as slash-separated text.
	pub fn Text(&self) -> String { self.Segments.join("/") }
}

use super::CoordinateCoordinate as Coordinate;
