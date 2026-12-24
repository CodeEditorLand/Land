//! # LibraryStore::Knowledge::FactKind: one fact family as a declaration
//!
//! ## Contract
//!
//! - `FactKind` rows `{ ID, Node, Callee, Arg, Field, Key, Side, Derivation,
//!   Claimed }` MUST declare one small AST pattern interpreted by the generic
//!   matcher.
//! - Rows MUST be declared through `Family!` (`Projection: "factkinds"`); a row
//!   not matching declared fields MUST be refused at write.
//!
//! ## Limits
//!
//! - A mined candidate is a `FactKind` with `Claimed: false` until a `Decision`
//!   promotes it.
//! - Declaration only; `Family!` derives the typed read/write surface.

Family! {

	FactKind,

	Schema: "Land.Knowledge.FactKind/dev",

	Table: Tabular::Storage::Table::Contract::Fact::FactKind::Const,

	Title: "FactKinds",

	Projection: "factkinds",

	Field {
		ID: String,

		Node: String,

		Callee: String,

		Arg: String,

		/// `Any` | `Member` | `Bare`: the callee form the pattern matches.
		#[serde(default)]
		Form: String,

		/// `Literal` (default) | `Text`: the key is a string literal, or literal
		/// else the expression's source text.
		#[serde(default)]
		Value: String,

		Field: Vec<String>,

		Key: String,

		Side: String,

		Derivation: String,

		Claimed: bool,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Node.is_empty() || Each.Derivation.is_empty() {
			return Err(String::from(
				"a fact kind needs an id, a node kind and a derivation",
			));
		}

		Ok(())
	},

	Message: "every fact kind names its id, node, callee, arg, fields, key, side and derivation",
}
