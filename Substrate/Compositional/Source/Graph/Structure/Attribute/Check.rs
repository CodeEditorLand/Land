//! # Graph::Structure::Attribute::Check: Attribute::Check

/// Check that the attribute is named and free of control characters.
pub fn Fn(Attribute:&super::Struct) -> Result<(), String> {

	super::Validate_Attribute(&Attribute.Body)
}
