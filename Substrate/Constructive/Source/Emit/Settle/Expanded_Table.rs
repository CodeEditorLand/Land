//! # Constructive::Emit::Settle::Expanded_Table: expanded-only registry tables

// The expanded-only tables (no template form): one declaration per table; a
// build script writes them all with `Settle_Expanded_Registries`.
Table_Expanded! {
	(
		Emit_Command_Registry,

		Contract::Command,

		Command_Registry::Fn,

		"Commands.rs"
	),

	(
		Emit_Terminals,

		Lifecycle::Terminal,

		Terminal_Registry::Fn,

		"Terminals.rs"
	),
}
