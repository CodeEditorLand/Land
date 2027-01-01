//! # Syntactic::TypeScript::Model::Declare::Import_Decl: one typed import declaration Container row
//!
//! ## Contract
//!
//! - One typed import declaration is the canonical
//!   `Carrier::Container<ImportDeclKind>` row; its typed fields live in `Body`.

/// Typed body of one typed import declaration Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// The imported binding names.
	pub Names: Vec<String>,

	/// The module specifier text.
	pub From: String,

	/// Whether the import is `import type`.
	pub Type_Only: bool,
}

/// Validates one typed import declaration row body.
pub fn Validate_Import_Decl(Body: &Body) -> Result<(), String> {
	if Body.From.trim().is_empty() {
		return Err(String::from(
			"TypeScript import declaration: module specifier must be stated",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ImportDeclKind,
	"TypeScriptImportDecl",
	Body,
	Validate_Import_Decl
);

/// Canonical typed import declaration Container row alias.
pub type DeclareImport_Decl = ::Carrier::Container<ImportDeclKind>;

/// Builds one typed import declaration row with its canonical identity.
pub fn New(Body: Body) -> DeclareImport_Decl {
	let ID =
		format!("TypeScriptImportDecl:{}:{}", Body.From, Body.Names.join("+"));

	ImportDeclKind::Row_Of(ID, Body)
}

use ::Carrier::ContainerRow;
