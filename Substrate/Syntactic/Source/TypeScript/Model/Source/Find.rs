//! # Syntactic::TypeScript::Model::Source::Find: Find

impl super::Struct {

	/// Find one declaration by name.
	pub fn Find(&self, Name:&str) -> Option<&Declaration> {
		self.Declarations.iter().find(|Each| Each.Name == Name)
	}
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Declare::Declaration::Struct as Declaration;
