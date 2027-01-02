//! # Syntactic::TypeScript::Emit::Section: typed module section constructors
//!
//! ## Contract
//!
//! - `Text` returns one verbatim header/comment/separator section
//!   (`ModuleSection::Text`).
//! - `Import`/`Import_Specifiers` build one typed `Import_Decl` section from
//!   binding names or typed specifiers (alias and inline `type` modifier), the
//!   module specifier and the type-only flag.
//! - `Interface`/`Interface_Typed`/`Type_Alias`/`Type_Alias_Typed` build typed
//!   `Type_Decl` sections from the declared name, export flag, heritage names,
//!   optional doc comment, generic type parameters and typed members or alias
//!   type; `Member`/`Property`/`Method_Member` build one typed interface member
//!   row; `Type_Param` builds one generic parameter row.
//! - `Const` builds one typed `Patch` const section from the name, export flag,
//!   optional doc comment, optional authored type text and typed `ModelValue`
//!   value; `Const_Typed` does the same with a typed `Model::Type` annotation
//!   rendered through `Emit::Type::Text`; `Declaration` wraps an already-built
//!   `DeclarePatch` section.
//! - `Export_All`/`Export_Types`/`Ambient`/`Arrow_Const` build the typed
//!   re-export, ambient const and zero-argument arrow const sections.
//! - `MUST` construct every declaration from the canonical `Model::Declare`/
//!   `Model::Module::Section` rows so generators never hand-print a declaration
//!   wrapper; only `Text` carries authored comment/header/separator text.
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

/// One typed import section from plain binding names.
pub fn Import(Names: &[&str], From: &str, Type_Only: bool) -> ModuleSection {
	ModuleSection::Import(crate::TypeScript::Model::Declare::Import_Decl::New(
		crate::TypeScript::Model::Declare::Import_Decl::Body {
			Names: Names.iter().map(|Each| (*Each).to_string()).collect(),
			From: From.to_string(),
			Type_Only,
			Specifiers: Vec::new(),
		},
	))
}

/// One typed import section from typed specifiers `(name, alias, type_only)`.
pub fn Import_Specifiers(
	From: &str,
	Type_Only: bool,
	Specifiers: &[(&str, Option<&str>, bool)],
) -> ModuleSection {
	ModuleSection::Import(crate::TypeScript::Model::Declare::Import_Decl::New(
		crate::TypeScript::Model::Declare::Import_Decl::Body {
			Names: Vec::new(),
			From: From.to_string(),
			Type_Only,
			Specifiers: Specifiers
				.iter()
				.map(|(Name, Alias, Type_Only)| {
					crate::TypeScript::Model::Declare::Import_Decl::Import_Specifier {
						Name: (*Name).to_string(),
						Alias: Alias.map(str::to_string),
						Type_Only: *Type_Only,
					}
				})
				.collect(),
		},
	))
}

/// One typed interface member row.
pub fn Member(Name: &str, Type: Type, Optional: bool) -> Type_Member_Row {
	Property(Name, Type, Optional, false, None)
}

/// One typed interface property member row.
pub fn Property(
	Name: &str,
	Type: Type,
	Optional: bool,
	Readonly: bool,
	Doc: Option<&str>,
) -> Type_Member_Row {
	crate::TypeScript::Model::Declare::Type_Member::New(
		crate::TypeScript::Model::Declare::Type_Member::Body {
			Name: Name.to_string(),
			Type,
			Optional,
			Readonly,
			Doc: Doc.map(str::to_string),
			Method: None,
		},
	)
}

/// One typed interface method member row.
pub fn Method_Member(
	Name: &str,
	Params: &[(&str, Type)],
	Return: Type,
	Doc: Option<&str>,
) -> Type_Member_Row {
	crate::TypeScript::Model::Declare::Type_Member::New(
		crate::TypeScript::Model::Declare::Type_Member::Body {
			Name: Name.to_string(),
			Type: Return,
			Optional: false,
			Readonly: false,
			Doc: Doc.map(str::to_string),
			Method: Some(
				crate::TypeScript::Model::Declare::Type_Member::Method_Signature {
					Params: Params
						.iter()
						.map(|(Param, Type)| {
							crate::TypeScript::Model::Declare::Type_Member::Method_Param {
								Name: (*Param).to_string(),
								Type: Type.clone(),
							}
						})
						.collect(),
				},
			),
		},
	)
}

/// One generic type parameter row.
pub fn Type_Param(
	Name: &str,
	Constraint: Option<Type>,
	Default: Option<Type>,
) -> Type_Param_Row {
	crate::TypeScript::Model::Declare::Type_Decl::Type_Param {
		Name: Name.to_string(),
		Constraint,
		Default,
	}
}

/// One typed interface declaration section.
pub fn Interface(
	Name: &str,

	Export: bool,

	Extends: &[&str],

	Members: Vec<Type_Member_Row>,
) -> ModuleSection {
	Interface_Typed(Name, Export, Extends, Members, None, Vec::new())
}

/// One typed interface declaration section with doc comment and generic
/// parameters.
pub fn Interface_Typed(
	Name: &str,

	Export: bool,

	Extends: &[&str],

	Members: Vec<Type_Member_Row>,

	Doc: Option<&str>,

	Type_Params: Vec<Type_Param_Row>,
) -> ModuleSection {
	ModuleSection::Type(crate::TypeScript::Model::Declare::Type_Decl::New(
		crate::TypeScript::Model::Declare::Type_Decl::Body {
			Name: Name.to_string(),
			Export,
			Members,
			Extends: Extends.iter().map(|Each| (*Each).to_string()).collect(),
			Alias: None,
			Doc: Doc.map(str::to_string),
			Type_Params,
		},
	))
}

/// One typed type-alias declaration section.
pub fn Type_Alias(Name: &str, Export: bool, Alias: Type) -> ModuleSection {
	Type_Alias_Typed(Name, Export, Alias, None, Vec::new())
}

/// One typed type-alias declaration section with doc comment and generic
/// parameters.
pub fn Type_Alias_Typed(
	Name: &str,
	Export: bool,
	Alias: Type,
	Doc: Option<&str>,
	Type_Params: Vec<Type_Param_Row>,
) -> ModuleSection {
	ModuleSection::Type(crate::TypeScript::Model::Declare::Type_Decl::New(
		crate::TypeScript::Model::Declare::Type_Decl::Body {
			Name: Name.to_string(),
			Export,
			Members: Vec::new(),
			Extends: Vec::new(),
			Alias: Some(Alias),
			Doc: Doc.map(str::to_string),
			Type_Params,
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

/// One typed const declaration section whose annotation is a typed model tail
/// rendered through `Emit::Type::Text`.
pub fn Const_Typed(
	Name: &str,
	Export: bool,
	Doc: Option<&str>,
	Type: Option<Type>,
	Value: ModelValue,
) -> Result<ModuleSection, String> {
	let Annotation = match Type {
		Some(Type) => Some(crate::TypeScript::Emit::Type::Text(&Type)?),

		None => None,
	};

	Ok(ModuleSection::Declaration(
		crate::TypeScript::Model::Declare::Patch::New(
			crate::TypeScript::Model::Declare::Patch::Body {
				Name: Name.to_string(),
				Value,
				Kind: Kind::Const,
				Export,
				Doc: Doc.map(str::to_string),
				Type: Annotation,
				Members: Vec::new(),
			},
		),
	))
}

/// One typed re-export-all section.
pub fn Export_All(From: &str) -> ModuleSection {
	ModuleSection::Export_All(
		crate::TypeScript::Model::Module::Section::Export_All {
			From: From.to_string(),
		},
	)
}

/// One typed named type re-export section.
pub fn Export_Types(Names: &[&str], From: Option<&str>) -> ModuleSection {
	ModuleSection::Export_Types(
		crate::TypeScript::Model::Module::Section::Export_Types {
			Names: Names.iter().map(|Each| (*Each).to_string()).collect(),
			From: From.map(str::to_string),
		},
	)
}

/// One typed ambient const declaration section.
pub fn Ambient(
	Name: &str,
	Export: bool,
	Doc: Option<&str>,
	Type: Type,
) -> ModuleSection {
	ModuleSection::Ambient(crate::TypeScript::Model::Module::Section::Ambient {
		Name: Name.to_string(),
		Export,
		Doc: Doc.map(str::to_string),
		Type,
	})
}

/// One typed zero-argument arrow const declaration section.
pub fn Arrow_Const(
	Name: &str,
	Export: bool,
	Doc: Option<&str>,
	Return_Type: Type,
	Returns: ModelValue,
) -> ModuleSection {
	ModuleSection::Arrow(crate::TypeScript::Model::Module::Section::Arrow_Const {
		Name: Name.to_string(),
		Export,
		Doc: Doc.map(str::to_string),
		Return_Type,
		Returns,
	})
}

/// One section from an already-built declaration patch.
pub fn Declaration(Value: Patch_Row) -> ModuleSection {
	ModuleSection::Declaration(Value)
}

use crate::TypeScript::Model::{
	Declare::{
		Kind::DeclareKindEnum as Kind,
		Patch::DeclarePatch as Patch_Row,
		Type_Decl::Type_Param as Type_Param_Row,
		Type_Member::DeclareType_Member as Type_Member_Row,
	},
	Module::Section::ModuleSection,
	Type::TypeScriptModelEnum as Type,
	Value::ModelValueEnum as ModelValue,
};
