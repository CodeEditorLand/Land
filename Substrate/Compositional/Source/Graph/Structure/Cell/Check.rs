//! # Graph::Structure::Cell::Check: Cell::Check

use super::Struct as Cell;
use crate::Graph::Structure::Port::Struct as Port;
use crate::Graph::Structure::Attribute::Struct as Attribute;

impl Cell {
	/// Check that the cell is named and its ports and attributes are unique.
	pub fn Check(&self) -> Result<(), String> {
		if self.ID.is_empty() {
			return Err(String::from("cell has no identity"));
		}

		if (|Value:&str| !Evidential::Field::Single_Line::Fn(&Value))(
			&self.ID,
		) {
			return Err(String::from(
				"cell identity contains a tab, newline or carriage return",
			));
		}

		if !Evidential::Field::Single_Line::Fn(&self.Body)
			|| !Evidential::Field::Single_Line::Fn(&self.Bitstream)
		{
			return Err(format!(
				"cell `{}` body or bitstream contains a tab, newline or \
				 carriage return",
				self.ID
			));
		}

		let mut Ports = BBTreeSet::new();

		for Port in &self.Ports {
			Port.Check()?;

			if !Ports.insert(Port.Name.as_str()) {
				return Err(format!(
					"cell `{}` repeats port `{}`",
					self.ID, Port.Name
				));
			}
		}

		let mut Attributes = BBTreeSet::new();

		for Attribute in &self.Attributes {
			Attribute.Check()?;

			if !Attributes.insert(Attribute.Name.as_str()) {
				return Err(format!(
					"cell `{}` repeats attribute `{}`",
					self.ID, Attribute.Name
				));
			}
		}

		Ok(())
	}
}
