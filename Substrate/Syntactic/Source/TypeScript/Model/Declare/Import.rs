//! # Syntactic::TypeScript::Model::Declare::Import: one parsed import Container row
//!
//! ## Contract
//!
//! - One import the parsed module carries is the canonical
//!   `Carrier::Container<ImportKind>` row; its typed field lives in `Body`.
//! - An import without a module specifier MUST be refused (`Validate_Import`).

/// Typed body of one parsed import Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// The module specifier text.
	pub From: String,
}

/// Validates one parsed import row body.
pub fn Validate_Import(Body: &Body) -> Result<(), String> {
	if Body.From.trim().is_empty() {
		return Err(String::from(
			"TypeScript import: module specifier must be stated",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ImportKind,
	"TypeScriptImport",
	Body,
	Validate_Import
);

/// Canonical parsed import Container row alias.
pub type DeclareImport = ::Carrier::Container<ImportKind>;

/// Builds one parsed import row with its canonical identity.
pub fn New(Body: Body) -> DeclareImport {
	ImportKind::Row_Of(format!("TypeScriptImport:{}", Body.From), Body)
}

use ::Carrier::ContainerRow;
