//! # Syntactic::TypeScript::Model::Module::Section: Section

/// One section of a generated module.
#[derive(Debug, Clone, PartialEq)]
pub enum Enum {
	/// Verbatim authored text (a header, a between-declaration tail or a final
	/// newline).
	Text(String),

	/// One typed generated declaration.
	Declaration(Patch),

	/// One typed `type` alias or `interface` declaration.
	Type(Type_Decl),

	/// One typed import declaration.
	Import(Import_Decl),
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
use crate::TypeScript::Model::Declare::Type_Decl::Struct as Type_Decl;
use crate::TypeScript::Model::Declare::Import_Decl::Struct as Import_Decl;
use crate::TypeScript::Model::Declare::Import::Struct as Import;
use crate::TypeScript::Model::Declare::Declaration::Struct as Declaration;
use crate::TypeScript::Model::Declare::Patch::Struct as Patch;
