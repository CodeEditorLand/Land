//! # Composite::Foundation::Coordinate::Coordinate::Text: Coordinate::Text

/// Render the coordinate as slash-separated text.
pub fn Fn(Coordinate: &super::Struct) -> String {
	Coordinate.Body.Segments.join("/")
}
