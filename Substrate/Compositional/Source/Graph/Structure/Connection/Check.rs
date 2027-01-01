//! # Graph::Structure::Connection::Check: Connection::Check

/// Check that both endpoints are valid nodes.
pub fn Fn(Connection: &super::Struct) -> Result<(), String> {
	super::Validate_Connection(&Connection.Body)
}
