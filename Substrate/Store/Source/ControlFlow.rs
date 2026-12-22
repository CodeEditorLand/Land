//! # LibraryStore::ControlFlow: a control-flow template stored as steps and ports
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

	Table: ControlFlow,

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

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a control-flow template",

			&[("Id", &Each.ID), ("Kind", &Each.Kind)],
		)?;

		Operational::Seal::One_Of(
			"control-flow template",

			&Each.ID,

			"kind",

			&Each.Kind,

			&["Call", "Try", "Branch", "Sequence", "Loop"],
		)?;

		Operational::Seal::Sealed(
			"control-flow template",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every control-flow template names its id, kind, steps, ports, args, site and digest",
}

/// SHA-256 over the template's identity, kind, steps, ports, args and site.
pub fn Digest_For(Each:&Type) -> String {

	Operational::Seal::Digest(&[
		&Each.ID,

		&Each.Kind,

		&Each.Steps.join(";"),

		&Each.Ports.join(","),

		&Each.Args.join(","),

		&Each.Site,
	])
}

/// The stored template for the boot `Advance` step: the probe, the call and
/// the fallback probe, with their rail ports.
fn Defaults_Decl() -> Vec<Type> {

	let mut Row = Type {
		Args:vec![String::from("Phase")],

		Digest:String::new(),

		ID:String::from("ControlFlow/Boot.Advance"),

		Kind:String::from("Sequence"),

		Ports:vec![
			String::from("Rail/Capability.TauriIPC"),

			String::from("Rail/Feature.Telemetry.Marks"),

			String::from("Rail/Policy.Catch"),
		],

		Site:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts:\
			 29",
		),

		Steps:vec![
			String::from("Probe(land:wb:phase:{Phase}:sent)"),

			String::from(
				"Call(MountainIPCInvoke, lifecycle:advancePhase, [Phase])",
			),

			String::from("Probe(land:wb:phase:{Phase}:threw)"),
		],
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
