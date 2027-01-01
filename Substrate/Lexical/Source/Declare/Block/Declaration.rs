//! # Lexical::Declare::Block::Declaration: one atom or shape declaration Container row
//!
//! ## Contract
//!
//! - One atom or shape declaration is the canonical
//!   `Carrier::Container<DeclarationKind>` row; its typed fields `Is_Atom`,
//!   `Name`, `Parameter` and `Body` live in `Body`, its identity is
//!   `<atom|shape>/<Name>`, and its provenance lives in `Origin`.
//! - A declaration without a stated name MUST be refused
//!   (`Validate_Declaration`).

pub mod New;

/// Typed body of one declaration Container row.
#[derive(Debug, Clone)]
pub struct Body {
	/// True for an `atom`, false for a `shape`.
	pub Is_Atom: bool,

	/// The declared name.
	pub Name: String,

	/// The declared parameter names.
	pub Parameter: Vec<String>,

	/// The declared body.
	pub Body: crate::Declare::Block::Body::BlockBodyEnumType,
}

/// Validates one declaration row body.
pub fn Validate_Declaration(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("declaration: name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	DeclarationKind,
	"Declaration",
	Body,
	Validate_Declaration
);

/// Canonical declaration Container row alias.
pub type BlockDeclaration = ::Carrier::Container<DeclarationKind>;
