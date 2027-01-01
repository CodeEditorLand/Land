//! # Graph::Structure::Connective::Validate: Connective::Validate

/// Check that every node and connection endpoint is valid and present.
pub fn Fn(Connective: &super::Struct) -> Result<(), String> {
	super::Validate_Connective(&Connective.Body)
}
