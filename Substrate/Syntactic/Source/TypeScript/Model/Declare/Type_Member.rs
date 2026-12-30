//! # Syntactic::TypeScript::Model::Declare::Type_Member: Type_Member

/// One typed member of a generated interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The member key.
	pub Name:String,

	/// The member's type.
	pub Type:Type,

	/// Whether the key is optional (`?`).
	pub Optional:bool,
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
