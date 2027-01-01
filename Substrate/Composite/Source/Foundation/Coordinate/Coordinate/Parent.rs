//! # Composite::Foundation::Coordinate::Coordinate::Parent: Coordinate::Parent

/// The parent coordinate, or `None` for the root.
pub fn Fn(Coordinate:&super::Struct) -> Option<super::Struct> {

	if Coordinate.Body.Segments.len() <= 1 {
		return None;
	}

	Some(super::New::Fn(
		Coordinate.Body.Segments[..Coordinate.Body.Segments.len() - 1].to_vec(),
	))
}
