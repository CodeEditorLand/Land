//! # Syntactic::TypeScript::Model::Declare::Patch: Patch

use std::collections::BTreeSet;

use crate::TypeScript::Model::Value::Enum as Value;
use crate::TypeScript::Model::Type::Enum as Type;
use crate::TypeScript::Model::Declare::Kind::Enum as Kind;

/// One generated declaration to compose into a source or module.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
	/// The declaration the value replaces or introduces.
	pub Name:String,

	/// The generated value.
	pub Value:Value,

	/// The declaration class.
	pub Kind:Kind,

	/// Whether the declaration carries `export `.
	pub Export:bool,

	/// The raw comment text emitted before the declaration.
	pub Doc:Option<String>,

	/// The type annotation, declare type or alias right-hand side.
	pub Type:Option<String>,

	/// The raw interface member text, joined with blank lines.
	pub Members:Vec<String>,
}
