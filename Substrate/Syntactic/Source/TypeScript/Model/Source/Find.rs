//! # Syntactic::TypeScript::Model::Source::Find: Find

/// Finds one declaration row by name.
pub fn Fn(Source:&super::ModelSourceRow, Name:&str) -> Option<&Declaration> {
	Source.Body.Declarations.iter().find(|Each| Each.Body.Name == Name)
}

use crate::TypeScript::Model::Declare::Declaration::DeclareDeclaration as Declaration;
