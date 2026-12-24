//! # Cfg::Cfg::Validate: Cfg::Validate

impl Cfg {
	/// Check that no flag name or value contains a line break or tab.
	pub fn Validate(&self) -> Result<(), String> {
		let Invalid =
			|Value:&str| !Evidential::Field::Single_Line::Fn(Value);

		for (Name, Value) in &self.Flags {
			if Invalid(Name) {
				return Err(format!(
					"cfg name `{Name}` contains a line break or tab"
				));
			}

			if let Some(Value) = Value {
				if Invalid(Value) {
					return Err(format!(
						"cfg value for `{Name}` contains a line break or tab"
					));
				}
			}
		}

		Ok(())
}
}

use super::Struct as Cfg;
