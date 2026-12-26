//! # Composite::Structure::Atlas::Node::Text: Node::Text

impl Node {

	/// The node's canonical single-line form.
	pub fn Text(&self) -> String {
		let Attributes:Vec<String> = self
			.Attributes
			.iter()
			.map(|(Key, Value)| format!("{Key}={Value}"))
			.collect();

		format!(
			"{}|{}|{}|{}",

			self.ID,

			self.Kind,

			self.Parent.as_deref().unwrap_or(""),

			Attributes.join(",")
		)
	}
}

use super::Struct as Node;

use crate::Structure::Atlas::Attributes::Fn as Attributes;
