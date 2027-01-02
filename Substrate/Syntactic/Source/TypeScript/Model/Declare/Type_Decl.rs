//! # Syntactic::TypeScript::Model::Declare::Type_Decl: one typed type declaration Container row
//!
//! ## Contract
//!
//! - One typed `type` alias or `interface` declaration is the canonical
//!   `Carrier::Container<TypeDeclKind>` row; its typed fields live in `Body`.
//! - `Extends` names the heritage interfaces of an interface declaration
//!   (`interface X extends Kind`), rendered by the module source skeleton so
//!   the OXC parser keeps the heritage clause while the machine replaces the
//!   body from typed members.
//! - `Member_Links` projects the canonical `Link<Contains>` relation from the
//!   declaration row to each interface member row.

/// Typed body of one typed type declaration Container row.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
	/// The declared name.
	pub Name: String,

	/// Whether the declaration carries `export `.
	pub Export: bool,

	/// The interface members; empty for a type alias.
	pub Members: Vec<Type_Member>,

	/// The heritage interface names an interface declaration extends.
	pub Extends: Vec<String>,

	/// The alias right-hand side; `Some` for a `type` alias, `None` for an
	/// interface.
	pub Alias: Option<Type>,

	/// The doc comment emitted before the declaration.
	pub Doc: Option<String>,

	/// The generic type parameters (`<T extends U = D>`).
	pub Type_Params: Vec<Type_Param>,
}

/// One generic type parameter of a typed declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct Type_Param {
	/// The parameter name.
	pub Name: String,

	/// The optional `extends` constraint.
	pub Constraint: Option<Type>,

	/// The optional default type.
	pub Default: Option<Type>,
}

/// Validates one typed type declaration row body.
pub fn Validate_Type_Decl(Body: &Body) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"TypeScript type declaration: name must be stated",
		));
	}

	if Body.Extends.iter().any(|Each| Each.trim().is_empty()) {
		return Err(String::from(
			"TypeScript type declaration: heritage name must be stated",
		));
	}

	if Body.Type_Params.iter().any(|Each| Each.Name.trim().is_empty()) {
		return Err(String::from(
			"TypeScript type declaration: type parameter name must be stated",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TypeDeclKind,
	"TypeScriptTypeDecl",
	Body,
	Validate_Type_Decl
);

/// Canonical typed type declaration Container row alias.
pub type DeclareType_Decl = ::Carrier::Container<TypeDeclKind>;

/// Builds one typed type declaration row with its canonical identity.
pub fn New(Body: Body) -> DeclareType_Decl {
	TypeDeclKind::Row_Of(format!("TypeScriptTypeDecl:{}", Body.Name), Body)
}

/// Canonical Contains links from one type declaration row to each member row.
pub fn Member_Links(
	Declaration: &DeclareType_Decl,
) -> Vec<::Carrier::Link<::Carrier::Contains>> {
	Declaration
		.Body
		.Members
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Declaration.NoticeID.clone(),
				Each.NoticeID.clone(),
				String::from("member"),
			)
		})
		.collect()
}

use ::Carrier::ContainerRow;

use crate::TypeScript::Model::{
	Declare::Type_Member::DeclareType_Member as Type_Member,
	Type::TypeScriptModelEnum as Type,
};
