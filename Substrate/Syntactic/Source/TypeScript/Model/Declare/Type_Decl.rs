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
