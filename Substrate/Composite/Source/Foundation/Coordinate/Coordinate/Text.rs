//! # Composite::Foundation::Coordinate::Coordinate::Text: Coordinate::Text

use super::Struct as Coordinate;

impl Coordinate {
	/// Render the coordinate as slash-separated text.
	pub fn Text(&self) -> String { self.Segments.join("/") }
}
