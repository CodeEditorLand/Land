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

	/// The member's property type, or the return type when `Method` is set
	/// (Term syntax; interpreted by the machine).
	pub Type: Type,

	/// Whether the key is optional (`?`).
	pub Optional: bool,

	/// Whether the property signature carries `readonly `.
	pub Readonly: bool,

	/// The doc comment emitted before the member.
	pub Doc: Option<String>,

	/// The method signature when the member is a method (`Name(A: T): R`).
	pub Method: Option<Method_Signature>,
}

/// One method signature on an interface member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method_Signature {
	/// The ordered method parameters.
	pub Params: Vec<Method_Param>,
}

/// One parameter of a method signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method_Param {
	/// The parameter name.
	pub Name: String,

	/// The parameter type.
	pub Type: Type,
}

/// Validates one typed interface member row body.
pub fn Validate_Type_Member(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"TypeScript type member: name must be stated",
		));
	}

	if let Some(Method) = &Body.Method {
		if Method
			.Params
			.iter()
			.any(|Each| Each.Name.trim().is_empty())
		{
			return Err(String::from(
				"TypeScript type member: method parameter name must be stated",
			));
		}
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
