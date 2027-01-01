//! # Composite::Foundation::Coordinate::Coordinate::Join: Coordinate::Join

/// A child coordinate with one segment appended.
pub fn Fn(Coordinate: &super::Struct, Segment: &str) -> super::Struct {
	let mut Segments = Coordinate.Body.Segments.clone();

	Segments.push(Segment.to_string());

	super::New::Fn(Segments)
}
