//! # Syntactic::TypeScript::Model::Declare::Declaration: one parsed declaration Container row
//!
//! ## Contract
//!
//! - One declaration in a parsed module is the canonical
//!   `Carrier::Container<DeclarationKind>` row; its typed fields live in
//!   `Body`.
//! - A declaration without a stated name MUST be refused
//!   (`Validate_Declaration`).

/// Typed body of one parsed declaration Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The declared name.
	pub Name: String,

	/// The declaration class.
	pub Kind: Kind,

	/// The type annotation text, when one was written.
	pub Type: Option<String>,
}

/// Validates one parsed declaration row body.
pub fn Validate_Declaration(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"TypeScript declaration: name must be stated",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	DeclarationKind,
	"TypeScriptDeclaration",
	Body,
	Validate_Declaration
);

/// Canonical parsed declaration Container row alias.
pub type DeclareDeclaration = ::Carrier::Container<DeclarationKind>;

/// Builds one parsed declaration row with its canonical identity.
pub fn New(Body: Body) -> DeclareDeclaration {
	let ID =
		format!("TypeScriptDeclaration:{}:{}", Body.Kind.Text(), Body.Name);

	DeclarationKind::Row_Of(ID, Body)
}

use ::Carrier::ContainerRow;

use crate::TypeScript::Model::Declare::Kind::DeclareKindEnum as Kind;
