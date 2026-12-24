//! # Syntactic::TypeScript::Model::Declare::Declaration: Declaration

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
use crate::TypeScript::Model::Declare::Kind::Enum as Kind;

/// One declaration in the parsed module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The declared name.
	pub Name:String,

	/// The declaration class.
	pub Kind:Kind,

	/// The type annotation text, when one was written.
	pub Type:Option<String>,
}
