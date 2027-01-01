//! # LibraryStore::Workflow::Need: why the system needs a tool, and the only door to it
//!
//! ## Contract
//!
//! - `Need` rows `{ Tool, Use, Reason, Gate }` MUST record one tool/dependency;
//!   `Use` MUST name the single sanctioned wrapper (the sealed `Use!` module).
//! - Rows MUST be declared through `Family!`; a Need without tool, use, reason
//!   or gate MUST be refused at write.
//!
//! ## Limits
//!
//! - Coupling stays hub-and-spoke through typed records; no direct
//!   crate-to-crate import.
//! - `Need_Consistent` gates the declaration.

Family! {

	Need,

	Schema: "Land.Knowledge.Need/dev",

	Table: Tabular::Storage::Table::Structure::Fault::Need::Const,

	Title: "Needs",

	Projection: "needs",

	Field {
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
		Tool: String::from("ast-grep"),

		Use: String::from("Use::ast_grep"),

		Reason: String::from("structural AST search and rewrite queries"),

		Gate: String::from("cargo test -p Build"),
	}]
}
