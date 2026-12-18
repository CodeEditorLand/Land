//! # Store::FactKind: one fact family as a declaration
//!
//! ## What this is
//!
//! `FactKind` rows: `{ Id, Node, Callee, Arg, Fields, Key, Side, Derivation,
//! Claimed }` - a small pattern over the source AST (node kind, callee or
//! member name, argument position, field extraction) that one generic matcher
//! interprets. A mined candidate is a `FactKind` with `Claimed: false` until a
//! `Decision` promotes it.
//!
//! Declared through `Family!` (`Projection: "factkinds"`).
//!
//! ## Why it exists
//!
//! The row shape, table and projection are declared once here; `Family!`
//! derives the typed read/write surface so no caller re-declares them.
//!
//! ## What it refuses
//!
//! - A row that does not match the declared fields: refused at write by the
//!   generated `Family!` surface.

Family! {

	FactKind,

	Schema: "Land.Knowledge.FactKind/dev",

	Table: FactKind,

	Title: "FactKinds",

	Projection: "factkinds",

	Fields {
		Id: String,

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

		Fields: Vec<String>,

		Key: String,

		Side: String,

		Derivation: String,

		Claimed: bool,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Node.is_empty() || Each.Derivation.is_empty() {
			return Err(String::from(
				"a fact kind needs an id, a node kind and a derivation",
			));
		}

		Ok(())
	},

	Message: "every fact kind names its id, node, callee, arg, fields, key, side and derivation",
}
