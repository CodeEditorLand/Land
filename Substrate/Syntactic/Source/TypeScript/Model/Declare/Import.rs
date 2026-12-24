//! # Syntactic::TypeScript::Model::Declare::Import: Import

use std::collections::BTreeSet;

/// One import the parsed module carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The module specifier text.
	pub From:String,
}
