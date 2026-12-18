//! # Store::FlowProjection: the stored projection of one control-flow template
//!
//! ## What this is
//!
//! `FlowProjection` rows: `{ Id, Template, Selection, Rails, Output_Digest,
//! Output_Kind, Status, Digest }` - one stored projection: a `ControlFlow`
//! template resolved for one `Selection` with its rail states
//! (`Rail=On|Off`), the digest of the resolved output, whether the output is a
//! `File`, a `Token` or `None`, and whether the projection is `Current`,
//! `Stale` or `Refused`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! The projection is the selected path, not a set of alternatives: the store
//! holds it so it can be diffed, reflowed and tested; the filesystem receives
//! only the resolved output as a build artefact. `S2::Reflow` recomputes a
//! projection when one of its rails or template steps changes.
//!
//! ## What it refuses
//!
//! - A projection without an id, template, selection, output kind or status.
//! - An output kind outside `File`, `Token`, `None`.
//! - A status outside `Current`, `Stale`, `Refused`.
//! - A digest that does not match the row.

Family! {

	FlowProjection,

	Schema: "Land.Knowledge.FlowProjection/dev",

	Table: FlowProjection,

	Title: "FlowProjections",

	Projection: "flow_projections",

	Key_Mode: Summary,

	Field {
		/// Canonical key `Template/Selection`.
		Id: String,

		/// The `ControlFlow` template id.
		Template: String,

		/// The selection the template was resolved for.
		Selection: String,

		/// The resolved rail states, each `Rail=On|Off`.
		Rails: Vec<String>,

		/// The digest of the resolved output (empty until emitted).
		Output_Digest: String,

		/// `File` | `Token` | `None`.
		Output_Kind: String,

		/// `Current` | `Stale` | `Refused`.
		Status: String,

		/// SHA-256 over the projection's identity, rails, output and status.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a flow projection",

			&[
				("Id", &Each.Id),

				("Template", &Each.Template),

				("Selection", &Each.Selection),

				("Output_Kind", &Each.Output_Kind),

				("Status", &Each.Status),
			],
		)?;

		crate::Seal::One_Of(
			"flow projection",

			&Each.Id,

			"output kind",

			&Each.Output_Kind,

			&["File", "Token", "None"],
		)?;

		crate::Seal::One_Of(
			"flow projection",

			&Each.Id,

			"status",

			&Each.Status,

			&["Current", "Stale", "Refused"],
		)?;

		for Rail in &Each.Rails {
			S!(Guard(
				Rail.contains('='),
				format!(
					"flow projection `{}` rail `{Rail}` is not Rail=State",

					Each.Id
				)
			));
		}

		crate::Seal::Sealed(
			"flow projection",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every flow projection names its id, template, selection, rails, output digest, output kind, status and digest",
}

/// The canonical id of one projection: `Template/Selection`.
pub fn Id_Of(Template:&str, Selection:&str) -> String {
	format!("{Template}/{Selection}")
}

/// SHA-256 over the projection's identity, rails, output and status.
pub fn Digest_For(Each:&Type) -> String {
	let mut Rails = Each.Rails.clone();

	Rails.sort();

	let Rails = Rails.join(";");

	crate::Seal::Digest(&[
		&Each.Id,
		&Each.Template,
		&Each.Selection,
		&Rails,
		&Each.Output_Digest,
		&Each.Output_Kind,
		&Each.Status,
	])
}

/// The stored projection of the boot `Advance` template for the desktop
/// selection: the rails are on, the output is a token.
fn Defaults_Decl() -> Vec<Type> {
	let mut Row = Type {
		Id:Id_Of("ControlFlow/Boot.Advance", "Desktop"),

		Template:String::from("ControlFlow/Boot.Advance"),

		Selection:String::from("Desktop"),

		Rails:vec![
			String::from("Rail/Capability.TauriIPC=On"),
			String::from("Rail/Feature.Telemetry.Marks=On"),
			String::from("Rail/Policy.Catch=On"),
		],

		Output_Digest:String::from("pending"),

		Output_Kind:String::from("Token"),

		Status:String::from("Stale"),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
