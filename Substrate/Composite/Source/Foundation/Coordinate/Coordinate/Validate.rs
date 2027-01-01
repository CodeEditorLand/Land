//! # Composite::Foundation::Coordinate::Coordinate::Validate: Coordinate::Validate

/// Check that no segment is empty or contains a slash or line break.
pub fn Fn(Coordinate:&super::Struct) -> Result<(), String> {

	super::Validate_Coordinate(&Coordinate.Body)
}
