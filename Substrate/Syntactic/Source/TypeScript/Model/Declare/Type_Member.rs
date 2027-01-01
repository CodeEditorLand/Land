//! # Syntactic::TypeScript::Model::Declare::Type_Member: one typed interface member Container row
//!
//! ## Contract
//!
//! - One typed member of a generated interface is the canonical
//!   `Carrier::Container<TypeMemberKind>` row; its typed fields live in `Body`.
//! - A member without a stated name MUST be refused (`Validate_Type_Member`).

/// Typed body of one typed interface member Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The member key.
	pub Name: String,

	/// The member's type (Term syntax; interpreted by the machine).
	pub Type: Type,

	/// Whether the key is optional (`?`).
	pub Optional: bool,
}

/// Validates one typed interface member row body.
pub fn Validate_Type_Member(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"TypeScript type member: name must be stated",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TypeMemberKind,
	"TypeScriptTypeMember",
	Body,
	Validate_Type_Member
);

/// Canonical typed interface member Container row alias.
pub type DeclareType_Member = ::Carrier::Container<TypeMemberKind>;

/// Builds one typed interface member row with its canonical identity.
pub fn New(Body: Body) -> DeclareType_Member {
	TypeMemberKind::Row_Of(format!("TypeScriptTypeMember:{}", Body.Name), Body)
}

use ::Carrier::ContainerRow;

use crate::TypeScript::Model::Type::TypeScriptModelEnum as Type;
