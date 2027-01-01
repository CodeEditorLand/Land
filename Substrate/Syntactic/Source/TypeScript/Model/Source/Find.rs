//! # Syntactic::TypeScript::Model::Source::Find: Find

/// Finds one declaration row by name.
pub fn Fn<'a>(
	Source: &'a super::ModelSourceRow,

	Name: &str,
) -> Option<&'a Declaration> {
	Source.Body.Declarations.iter().find(|Each| Each.Body.Name == Name)
}

use crate::TypeScript::Model::Declare::Declaration::DeclareDeclaration as Declaration;
