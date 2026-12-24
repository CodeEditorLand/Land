//! # Composite::Material::Provider::Qualification::Text: Qualification::Text

use super::Struct as Qualification;

impl Qualification {
	/// The qualification's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}|{}", self.Operation, self.Evidence)
	}
}
