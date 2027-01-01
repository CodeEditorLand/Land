//! # Build::Build::Validate: Build::Validate

impl Build {

	/// Check that no directive field contains a line break or tab.
	pub fn Validate(&self) -> Result<(), String> {
		let Invalid = |Value:&str| !Evidential::Field::Single_Line::Fn(Value);

		for Path in &self.Rerun {
			if Invalid(Path) {
				return Err(format!(
					"build watch path `{Path}` contains a line break or tab"
				));
			}
		}

		for Name in &self.Env_Watch {
			if Invalid(Name) {
				return Err(format!(
					"build env watch `{Name}` contains a line break or tab"
				));
			}
		}

		for (Key, Value) in &self.Env {
			if Invalid(Key) || Invalid(Value) {
				return Err(format!(
					"build environment `{Key}` contains a line break or tab"
				));
			}
		}

		for (Key, Value) in &self.Cfg {
			if Invalid(Key) || Value.as_deref().is_some_and(Invalid) {
				return Err(format!(
					"build cfg `{Key}` contains a line break or tab"
				));
			}
		}

		for Name in &self.Check {
			if Invalid(Name) {
				return Err(format!(
					"build check cfg `{Name}` contains a line break or tab"
				));
			}
		}

		for Message in &self.Warning {
			if Invalid(Message) {
				return Err(format!(
					"build warning `{Message}` contains a line break or tab"
				));
			}
		}

		Ok(())
	}
}

use super::BuildBuild as Build;
