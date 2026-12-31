//! # Graph::Structure::Port::Check: Port::Check

impl Port {
	/// Check that the port is named and free of control characters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("cell port has no name"));
		}

		if !Evidential::Field::Single_Line::Fn(&self.Name) {
			return Err(format!(
				"cell port `{}` contains a tab, newline or carriage return",
				self.Name
			));
		}

		Ok(())
	}
}

use super::StructurePort as Port;
