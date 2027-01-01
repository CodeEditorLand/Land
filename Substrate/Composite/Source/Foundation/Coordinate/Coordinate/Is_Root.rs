//! # Composite::Foundation::Coordinate::Coordinate::Is_Root: Coordinate::Is_Root

/// Whether the coordinate is the root.
pub fn Fn(Coordinate: &super::Struct) -> bool {
	Coordinate.Body.Segments.is_empty()
}
