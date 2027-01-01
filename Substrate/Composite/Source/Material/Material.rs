//! # Composite::Material::Material: one material as a canonical Container row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<MaterialKind>` row: its
//!   typed fields (`Name`, `Division`, `Operation`, `Input`, `Output`) live
//!   in `Body` and its identity is `NoticeID`.
//! - `New::Fn` builds one row with the canonical `Composite::Material` origin;
//!   `Check::Fn` refuses an empty name, operation, input or output, a delimiter
//!   in a field and an operation outside its Division.
//!
//! ## Limits
//!
//! - A pure value row; text, parsing and digest stay in the child modules.

pub mod Address;

pub mod Check;

pub mod Digest;

pub mod New;

pub mod Parse;

pub mod Text;

/// Typed body of one material Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {

	/// The material's name.
	pub Name:String,

	/// The Division that owns it.
	pub Division:Division,

	/// The Operation within the Division.
	pub Operation:String,

	/// The input kind.
	pub Input:String,

	/// The output kind.
	pub Output:String,
}

/// Validates one material row body.
pub fn Validate_Material(Body:&Body) -> Result<(), String> {

	if Body.Name.is_empty() {
		return Err(String::from("material has no name"));
	}

	for (Label, Value) in [
		("name", &Body.Name),

		("operation", &Body.Operation),

		("input", &Body.Input),

		("output", &Body.Output),
	] {
		if Value.contains('|')

			|| Value.contains('\n')

			|| Value.contains('\r')

		{
			return Err(format!(
				"material `{}` {Label} contains a delimiter",

				Body.Name
			));
		}
	}

	if Body.Operation.is_empty() {
		return Err(format!("material `{}` has no Operation", Body.Name));
	}

	if !Body.Division.Has_Operation(&Body.Operation) {
		return Err(format!(
			"material `{}` names Operation `{}` outside Division `{}`",

			Body.Name,

			Body.Operation,

			Body.Division.Name()
		));
	}

	if Body.Input.is_empty() || Body.Output.is_empty() {
		return Err(format!(
			"material `{}` must name its input and output kinds",

			Body.Name
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(MaterialKind, "Material", Body, Validate_Material);

/// Canonical material Container row alias.
pub type Struct = ::Carrier::Container<MaterialKind>;

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
