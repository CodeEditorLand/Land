//! # Syntactic::TypeScript::Model::Declare::Type_Decl: Type_Decl

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
use crate::TypeScript::Model::Declare::Type_Member::Struct as Type_Member;

/// One typed `type` alias or `interface` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The declared name.
	pub Name:String,

	/// Whether the declaration carries `export `.
	pub Export:bool,

	/// The interface members; empty for a type alias.
	pub Members:Vec<Type_Member>,

	/// The alias right-hand side; `Some` for a `type` alias, `None` for an
	/// interface.
	pub Alias:Option<Type>,
}
