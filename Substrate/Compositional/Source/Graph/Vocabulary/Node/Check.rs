//! # Graph::Vocabulary::Node::Check: Node::Check

impl Node {
	/// Check that the node has a non-empty name without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name().is_empty() {
			return Err(format!(
				"backplane node of kind `{}` has no name",
				self.Kind()
			));
		}

		let Name = self.Name();

		if Name.contains(':') || Name.contains('|') {
			return Err(format!(
				"backplane node of kind `{}` contains a key delimiter",
				self.Kind()
			));
		}

		if !Evidential::Field::Single_Line::Fn(&Name) {
			return Err(format!(
				"backplane node of kind `{}` contains a tab, newline or \
				 carriage return",
				self.Kind()
			));
		}

		Ok(())
	}
}

use super::VocabularyNode as Node;
