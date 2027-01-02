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

	/// One typed `export * from "<From>";` re-export.
	Export_All(Export_All),

	/// One typed `export type { ... }[ from "<From>"];` re-export.
	Export_Types(Export_Types),

	/// One typed ambient const declaration (`declare const Name: Type;`).
	Ambient(Ambient),

	/// One typed zero-argument arrow const whose body is a typed value.
	Arrow(Arrow_Const),
}

/// One `export * from "<From>";` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export_All {
	/// The module specifier.
	pub From: String,
}

/// One `export type { ... }[ from "<From>"];` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export_Types {
	/// The re-exported type names.
	pub Names: Vec<String>,

	/// The optional module specifier.
	pub From: Option<String>,
}

/// One ambient const declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct Ambient {
	/// The declared name.
	pub Name: String,

	/// Whether the declaration carries `export `.
	pub Export: bool,

	/// The doc comment emitted before the declaration.
	pub Doc: Option<String>,

	/// The declared type.
	pub Type: Type,
}

/// One zero-argument arrow const with a typed return and typed value body.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrow_Const {
	/// The declared name.
	pub Name: String,

	/// Whether the declaration carries `export `.
	pub Export: bool,

	/// The doc comment emitted before the declaration.
	pub Doc: Option<String>,

	/// The declared return type.
	pub Return_Type: Type,

	/// The returned value expression.
	pub Returns: Value,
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
	Value::ModelValueEnum as Value,
};
