//! # Syntactic::TypeScript::Model::Declare::Import_Decl: Import_Decl

use std::collections::BTreeSet;

/// One typed import declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The imported binding names.
	pub Names:Vec<String>,

	/// The module specifier text.
	pub From:String,

	/// Whether the import is `import type`.
	pub Type_Only:bool,
}
