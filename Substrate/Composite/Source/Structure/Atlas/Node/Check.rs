//! # Composite::Structure::Atlas::Node::Check: Node::Check

impl Node {

	/// Check the node's own shape.
	pub fn Check(&self) -> Result<(), String> {
		if self.ID.is_empty() {
			return Err(String::from("atlas node has no id"));
		}

		if self.Kind.is_empty() {
			return Err(format!("atlas node `{}` has no kind", self.ID));
		}

		if self.ID.chars().any(|Each| Each == '|' || Each.is_whitespace())

			|| self.Kind.chars().any(|Each| Each == '|' || Each.is_whitespace())

			|| self.Parent.as_deref().is_some_and(|Parent| {
				Parent.is_empty()

					|| Parent
						.chars()
						.any(|Each| Each == '|' || Each.is_whitespace())
			}) {
			return Err(format!(
				"atlas node `{}` id, kind or parent contains a delimiter",

				self.ID
			));
		}

		if self.Parent.as_deref() == Some(self.ID.as_str()) {
			return Err(format!("atlas node `{}` is its own parent", self.ID));
		}

		let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

		for (Key, Value) in &self.Attributes {
			if Key.is_empty() {
				return Err(format!(
					"atlas node `{}` has an attribute without a key",

					self.ID
				));
			}

			if !Seen.insert(Key.as_str()) {
				return Err(format!(
					"atlas node `{}` repeats attribute `{Key}`",

					self.ID
				));
			}

			if Key.contains('|')

				|| Key.contains(',')

				|| Key.contains('=')

				|| Key.contains('\n')

				|| Key.contains('\r')

				|| Value.contains('|')

				|| Value.contains(',')

				|| Value.contains('\n')

				|| Value.contains('\r')

			{
				return Err(format!(
					"atlas node `{}` attribute `{Key}` contains a delimiter",

					self.ID
				));
			}
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use super::Struct as Node;

use crate::Structure::Atlas::Attributes::Fn as Attributes;
