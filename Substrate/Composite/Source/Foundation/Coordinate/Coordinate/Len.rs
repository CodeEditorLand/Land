//! # Composite::Foundation::Coordinate::Coordinate::Len: Coordinate::Len

/// Number of path segments.
pub fn Fn(Coordinate: &super::Struct) -> usize {
	Coordinate.Body.Segments.len()
}
