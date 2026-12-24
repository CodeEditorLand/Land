//! # LibraryStore::Lifecycle::ControlFlow: a control-flow template stored as steps and ports
//!
//! ## Contract
//!
//! - `ControlFlow` rows `{ ID, Kind, Steps, Ports, Args, Site, Digest }` MUST
//!   record one stored template; `Kind` is `Call`, `Try`, `Branch`, `Sequence`
//!   or `Loop`; rows are self-sealing.
//! - A template without id or kind, or a kind outside the five, MUST be
//!   refused.
//!
//! ## Limits
//!
//! - `FlowProjection` emits only the selected path; unchosen steps and strings
//!   never reach emitted code.
//! - No boot program branching on the filesystem.
//! - A digest that does not match the row.

Family! {

	ControlFlow,

	Schema: "Land.Knowledge.ControlFlow/dev",

	Table: Tabular::Storage::Table::S2::Flow::ControlFlow::Const,

	Title: "ControlFlows",

	Projection: "control_flows",

	Key_Mode: Summary,

	Field {
		/// Stable template id (`ControlFlow/Boot.Advance`).
		ID: String,

		/// `Call` | `Try` | `Branch` | `Sequence` | `Loop`.
		Kind: String,

		/// The ordered step expressions.
		Steps: Vec<String>,

		/// The rails the template's branches depend on.
		Ports: Vec<String>,

		/// The template's parameters.
		Args: Vec<String>,

		/// The authored site (`path:line`) the template came from.
		Site: String,

		/// SHA-256 over the template's identity, kind, steps, ports and args.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a control-flow template",

			&[("Id", &Each.ID), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of::Fn(
			"control-flow template",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Call", "Try", "Branch", "Sequence", "Loop"],
		)?;

		Operational::Seal::Sealed::Fn(
			"control-flow template",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every control-flow template names its id, kind, steps, ports, args, site and digest",
}

#[path = "ControlFlow/Digest_For.rs"]
pub mod Digest_For;

#[path = "ControlFlow/Defaults_Decl.rs"]
pub mod Defaults_Decl;

