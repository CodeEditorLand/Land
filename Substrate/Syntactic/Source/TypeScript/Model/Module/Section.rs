//! # Syntactic::TypeScript::Model::Module::Section: Section

/// One section of a generated module.
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleSection {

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

use crate::TypeScript::Model::{
	Declare::{
		Declaration::DeclareDeclaration as Declaration,
		Import::DeclareImport as Import,
		Import_Decl::DeclareImport_Decl as Import_Decl,
		Patch::DeclarePatch as Patch,
		Type_Decl::DeclareType_Decl as Type_Decl,
	},
	Type::TypeScriptModelEnum as Type,
};
