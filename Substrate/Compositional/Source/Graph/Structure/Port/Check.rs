//! # Graph::Structure::Port::Check: Port::Check

/// Check that the port is named and free of control characters.
pub fn Fn(Port: &super::Struct) -> Result<(), String> {
	super::Validate_Port(&Port.Body)
}
