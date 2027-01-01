//! # Syntactic::TypeScript::Model::Declare::Patch: one generated declaration Container row
//!
//! ## Contract
//!
//! - One generated declaration to compose into a source or module is the
//!   canonical `Carrier::Container<PatchKind>` row; its typed fields live in
//!   `Body`, its identity is `NoticeID` and its origin is the `Origin` slot.
//! - A patch without a stated name MUST be refused (`Validate_Patch`).

/// Typed body of one generated declaration patch Container row.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
	/// The declaration the value replaces or introduces.
	pub Name: String,

	/// The generated value (Term syntax; interpreted by the machine).
	pub Value: Value,

	/// The declaration class.
	pub Kind: Kind,

	/// Whether the declaration carries `export `.
	pub Export: bool,

	/// The raw comment text emitted before the declaration.
	pub Doc: Option<String>,

	/// The type annotation, declare type or alias right-hand side.
	pub Type: Option<String>,

	/// The raw interface member text, joined with blank lines.
	pub Members: Vec<String>,
}

/// Validates one generated declaration patch row body.
pub fn Validate_Patch(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("TypeScript patch: name must be stated"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	PatchKind,
	"TypeScriptDeclarePatch",
	Body,
	Validate_Patch
);

/// Canonical generated declaration patch Container row alias.
pub type DeclarePatch = ::Carrier::Container<PatchKind>;

/// Builds one generated declaration patch row with its canonical identity.
pub fn New(Body: Body) -> DeclarePatch {
	let ID =
		format!("TypeScriptDeclarePatch:{}:{}", Body.Kind.Text(), Body.Name);

	PatchKind::Row_Of(ID, Body)
}

use ::Carrier::ContainerRow;

use crate::TypeScript::Model::{
	Declare::Kind::DeclareKindEnum as Kind,
	Value::ModelValueEnum as Value,
};
