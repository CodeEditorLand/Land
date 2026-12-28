//! # Syntactic::TypeScript::Model::Source::Collisions: Collisions

impl super::Struct {

	/// Refuse duplicate declarations in the parsed module.
	///
	/// # Errors
	///
	/// Returns the name and classes of the first duplicated symbol.
	pub fn Collisions(&self) -> Result<(), String> {
		let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

		for Each in &self.Declarations {
			if !Seen.insert(Each.Name.as_str()) {
				return Err(format!(
					"duplicate declaration `{}` ({})",

					Each.Name,

					Each.Kind.Text()
				));
			}
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use crate::TypeScript::Model::Declare::Kind::Enum as Kind;
