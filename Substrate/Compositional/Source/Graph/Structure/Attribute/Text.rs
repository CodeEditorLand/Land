//! # Graph::Structure::Attribute::Text: Attribute::Text

use super::Struct as Attribute;

impl Attribute {
	/// The attribute's canonical line.
	pub fn Text(&self) -> String {
		format!("attr\t{}\t{}", self.Name, self.Value)
	}
}
