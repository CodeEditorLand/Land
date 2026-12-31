//! # Graph::Structure::Attribute::Check: Attribute::Check

impl Attribute {
	/// Check that the attribute is named and free of control characters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("cell attribute has no name"));
		}

		if !Evidential::Field::Single_Line::Fn(&self.Name)
			|| !Evidential::Field::Single_Line::Fn(&self.Value)
		{
			return Err(format!(
				"cell attribute `{}` contains a tab, newline or carriage \
				 return",
				self.Name
			));
		}

		Ok(())
	}
}

use super::StructureAttribute as Attribute;
