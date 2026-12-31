//! # Graph::Structure::Attribute::Text: Attribute::Text

impl Attribute {
	/// The attribute's canonical line.
	pub fn Text(&self) -> String {
		format!("attr\t{}\t{}", self.Name, self.Value)
	}
}

use super::StructureAttribute as Attribute;
