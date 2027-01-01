//! # Composite::Foundation::Coordinate::Coordinate::Is_Empty: Coordinate::Is_Empty

/// Whether the coordinate addresses nothing.
pub fn Fn(Coordinate:&super::Struct) -> bool {

	Coordinate.Body.Segments.is_empty()
}
