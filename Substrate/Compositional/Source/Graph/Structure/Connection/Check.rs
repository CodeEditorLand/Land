//! # Graph::Structure::Connection::Check: Connection::Check

impl Connection {
	/// Check that both endpoints are valid nodes.
	pub fn Check(&self) -> Result<(), String> {
		self.From.Check()?;

		self.To.Check()?;

		Ok(())
	}
}

use super::StructureConnection as Connection;
