//! # Store::Need: why the system needs a tool, and the only door to it
//!
//! ## What this is
//!
//! `Need` rows: `{ Tool, Use, Reason, Gate }`. One row per tool/dependency the
//! system uses; `Use` names the single sanctioned wrapper (the sealed `Use!`
//! module), so nothing calls the raw crate directly.
//!
//! Declared through `Family!`: the struct, key, table read/write, validation
//! and `Need_Consistent` check all come from the one declaration below.
//!
//! ## Why it exists
//!
//! PROTECT.md: every usage/flow (past, present, future, x N) has a Need and
//! goes through one Use door, so coupling stays hub-and-spoke through typed
//! records and never becomes direct crate-to-crate imports (no spaghetti, no
//! backtracking).
//!
//! ## What it refuses
//!
//! - A Need without a tool, use, reason or gate: refused at write.

crate::Family! {

	Need,

	Schema: "Land.Knowledge.Need/dev",

	Table: Need,

	Title: "Needs",

	Projection: "needs",

	Fields {
		Tool: String,

		Use: String,

		Reason: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.Tool.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Tool.is_empty()

			|| Each.Use.is_empty()

			|| Each.Reason.is_empty()

			|| Each.Gate.is_empty()

		{
			return Err(String::from(
				"a need needs a tool, a use, a reason and a gate",
			));
		}

		Ok(())
	},

	Message: "every Need names a tool, a Use door, a reason and a gate, and has a Need key",
}

/// The needs the system declares today.
fn Defaults_Decl() -> Vec<Type> {
	vec![Type {
		Tool:String::from("ast-grep"),

		Use:String::from("Use::ast_grep"),

		Reason:String::from("structural AST search and rewrite queries"),

		Gate:String::from("cargo test -p Build"),
	}]
}
