//! # Store::ControlFlow: a control-flow template stored as steps and ports
//!
//! ## What this is
//!
//! `ControlFlow` rows: `{ Id, Kind, Steps, Ports, Args, Site, Digest }` - one
//! stored control-flow template: `Kind` is `Call`, `Try`, `Branch`, `Sequence`
//! or `Loop`; `Steps` are the ordered step expressions; `Ports` are the rails
//! the template's branches depend on; `Args` are its parameters; `Site` is
//! the authored site the template came from. The row is self-sealing.
//!
//! ## Why it exists
//!
//! A boot program like `Boot/Main.ts` projected `if (typeof Invoke)`,
//! `try/catch` and `performance.mark` branches onto the filesystem. As a
//! stored template, the branch is a rail port and `FlowProjection` emits only
//! the selected path (or nothing); the unchosen steps and strings never reach
//! the emitted code.
//!
//! ## What it refuses
//!
//! - A template without an id or kind.
//! - A kind outside `Call`, `Try`, `Branch`, `Sequence`, `Loop`.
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
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a control-flow template",

			&[("Id", &Each.Id), ("Kind", &Each.Kind)],
		)?;

		crate::Seal::One_Of(
			"control-flow template",

			&Each.Id,

			"kind",

			&Each.Kind,

			&["Call", "Try", "Branch", "Sequence", "Loop"],
		)?;

		crate::Seal::Sealed(
			"control-flow template",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every control-flow template names its id, kind, steps, ports, args, site and digest",
}

/// SHA-256 over the template's identity, kind, steps, ports, args and site.
pub fn Digest_For(Each:&Type) -> String {
	crate::Seal::Digest(&[
		&Each.Id,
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
		Id:String::from("ControlFlow/Boot.Advance"),

		Kind:String::from("Sequence"),

		Steps:vec![
			String::from("Probe(land:wb:phase:{Phase}:sent)"),
			String::from(
				"Call(MountainIPCInvoke, lifecycle:advancePhase, [Phase])",
			),
			String::from("Probe(land:wb:phase:{Phase}:threw)"),
		],

		Ports:vec![
			String::from("Rail/Capability.TauriIPC"),
			String::from("Rail/Feature.Telemetry.Marks"),
			String::from("Rail/Policy.Catch"),
		],

		Args:vec![String::from("Phase")],

		Site:String::from(
			"Element/Rest/Configuration/Source/Rewrite/Programs/Boot/Main.ts:\
			 29",
		),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
