//! # Syntactic::TypeScript::Emit::Section: typed module section constructors
//!
//! ## Contract
//!
//! - `Text` returns one verbatim header/comment/separator section
//!   (`ModuleSection::Text`).
//! - `Import` builds one typed `Import_Decl` section from binding names, the
//!   module specifier and the type-only flag; `Interface`/`Type_Alias` build
//!   typed `Type_Decl` sections from the declared name, export flag, heritage
//!   names and typed members or alias type; `Member` builds one typed interface
//!   member row.
//! - `Const` builds one typed `Patch` const section from the name, export flag,
//!   optional doc comment, optional type annotation and typed `ModelValueEnum`
//!   value; `Declaration` wraps an already-built `DeclarePatch` section.
//! - `MUST` construct every declaration from the canonical `Model::Declare`
//!   rows so generators never hand-print a declaration wrapper; only `Text`
//!   carries authored comment/header/separator text.
//!
//! ## Limits
//!
//! - Section rows only; `Emit::Module::Fn` owns composing and printing through
//!   the existing `Machine::Entry::Render_Module` path.
//! - Does not type-check declarations; the shared write stage validates the
//!   emitted TypeScript at its real path.

/// One verbatim header, comment or separator section.
pub fn Text(Value: &str) -> ModuleSection {
	ModuleSection::Text(Value.to_string())
}

/// One typed import section.
pub fn Import(Names: &[&str], From: &str, Type_Only: bool) -> ModuleSection {
	ModuleSection::Import(crate::TypeScript::Model::Declare::Import_Decl::New(
		crate::TypeScript::Model::Declare::Import_Decl::Body {
			Names: Names.iter().map(|Each| (*Each).to_string()).collect(),
			From: From.to_string(),
			Type_Only,
		},
	))
}

/// One typed interface member row.
pub fn Member(Name: &str, Type: Type, Optional: bool) -> Type_Member_Row {
	crate::TypeScript::Model::Declare::Type_Member::New(
		crate::TypeScript::Model::Declare::Type_Member::Body {
			Name: Name.to_string(),
			Type,
			Optional,
		},
	)
}

/// One typed interface declaration section.
pub fn Interface(
	Name: &str,

	Export: bool,

	Extends: &[&str],

	Members: Vec<Type_Member_Row>,
) -> ModuleSection {
	ModuleSection::Type(crate::TypeScript::Model::Declare::Type_Decl::New(
		crate::TypeScript::Model::Declare::Type_Decl::Body {
			Name: Name.to_string(),
			Export,
			Members,
			Extends: Extends.iter().map(|Each| (*Each).to_string()).collect(),
			Alias: None,
		},
	))
}

/// One typed type-alias declaration section.
pub fn Type_Alias(Name: &str, Export: bool, Alias: Type) -> ModuleSection {
	ModuleSection::Type(crate::TypeScript::Model::Declare::Type_Decl::New(
		crate::TypeScript::Model::Declare::Type_Decl::Body {
			Name: Name.to_string(),
			Export,
			Members: Vec::new(),
			Extends: Vec::new(),
			Alias: Some(Alias),
		},
	))
}

/// One typed const declaration section.
pub fn Const(
	Name: &str,

	Export: bool,

	Doc: Option<&str>,

	Type: Option<&str>,

	Value: ModelValue,
) -> ModuleSection {
	ModuleSection::Declaration(crate::TypeScript::Model::Declare::Patch::New(
		crate::TypeScript::Model::Declare::Patch::Body {
			Name: Name.to_string(),
			Value,
			Kind: Kind::Const,
			Export,
			Doc: Doc.map(str::to_string),
			Type: Type.map(str::to_string),
			Members: Vec::new(),
		},
	))
}

/// One section from an already-built declaration patch.
pub fn Declaration(Value: Patch_Row) -> ModuleSection {
	ModuleSection::Declaration(Value)
}

use crate::TypeScript::Model::{
	Declare::{
		Kind::DeclareKindEnum as Kind,
		Patch::DeclarePatch as Patch_Row,
		Type_Member::DeclareType_Member as Type_Member_Row,
	},
	Module::Section::ModuleSection,
	Type::TypeScriptModelEnum as Type,
	Value::ModelValueEnum as ModelValue,
};
