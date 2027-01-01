//! # Factory::Declaration: generic authored declarations
//!
//! ## Contract
//!
//! - `Declare! { Kind Name { Field: value, ... } }` MUST parse into owned
//!   `Declaration::FactoryDeclaration` Container rows
//!   (`Carrier::Container<DeclarationKind>`): kinds and field names stay open;
//!   the typed body `Body` carries `Kind`, `Name` and `Field`.
//! - `New(Kind, Name, Field)` builds one canonical declaration row with
//!   identity `<Kind>:<Name>` and the `Factory::Declaration` origin.
//! - A block not `Kind Name { ... }` MUST be refused with the expected shape; a
//!   field not `Name: value` MUST be refused with its position.
//!
//! ## Limits
//!
//! - Pure data; no domain words known here.
//! - A provider or build adapter maps records to the consumer model.
//! - Source that cannot be lexed as Rust tokens: returned with the lexer's
//!   message.
//!
//! Schema index: this file holds `Declaration::Body`/`DeclarationKind` and
//! declares its children.

pub mod All;

pub mod Binding;

pub mod Collect;

pub mod ErrorDeclaration;

pub mod Errors;

pub mod Parse;

pub mod ParseFields;

pub mod Unquote;

/// Typed body of one authored declaration Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {

	/// Open declaration kind.
	pub Kind: String,

	/// Declaration name.
	pub Name: String,

	/// Authored field bindings in order.
	pub Field: Vec<Binding::DeclarationBinding>,
}

/// Validates one authored declaration row body.
pub fn Validate_Declaration(Body: &Body) -> Result<(), String> {

	if Body.Kind.trim().is_empty() || Body.Name.trim().is_empty() {
		return Err(String::from(
			"declaration: kind and name must not be empty",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	DeclarationKind,

	"Declaration",

	Body,

	Validate_Declaration
);

/// Canonical authored declaration Container row alias.
pub type FactoryDeclaration = ::Carrier::Container<DeclarationKind>;

/// Builds one authored declaration row with its canonical identity and origin.
pub fn New(
	Kind: String,

	Name: String,

	Field: Vec<Binding::DeclarationBinding>,
) -> FactoryDeclaration {

	let ID = format!("{Kind}:{Name}");

	let mut Row = DeclarationKind::Row_Of(ID, Body { Kind, Name, Field });

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Factory::Declaration"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
