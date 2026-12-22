//! # LibraryStore::FlowProjection: the stored projection of one control-flow template
//!
//! ## Contract
//!
//! - `FlowProjection` rows `{ ID, Template, Selection, Rails, Output_Digest,
//!   Output_Kind, Status, Digest }` MUST record one projection; `Output_Kind`
//!   is `File`, `Token` or `None`; `Status` is `Current`, `Stale` or `Refused`;
//!   rows are self-sealing.
//! - A projection without id, template, selection, output kind or status, a
//!   kind/status outside the declared sets, or a mismatched digest MUST be
//!   refused.
//!
//! ## Limits
//!
//! - The projection is the selected path, not alternatives; the filesystem
//!   receives only the resolved artefact.
//! - `S2::Reflow` recomputes when a rail or template step changes.

Family! {

	FlowProjection,

	Schema: "Land.Knowledge.FlowProjection/dev",

	Table: FlowProjection,

	Title: "FlowProjections",

	Projection: "flow_projections",

	Key_Mode: Summary,

	Field {
		/// Canonical key `Template/Selection`.
		ID: String,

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

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a flow projection",

			&[
				("Id", &Each.ID),

				("Template", &Each.Template),

				("Selection", &Each.Selection),

				("Output_Kind", &Each.Output_Kind),

				("Status", &Each.Status),
			],
		)?;

		Operational::Seal::One_Of(
			"flow projection",

			&Each.ID,

			"output kind",

			&Each.Output_Kind,

			&["File", "Token", "None"],
		)?;

		Operational::Seal::One_Of(
			"flow projection",

			&Each.ID,

			"status",

			&Each.Status,

			&["Current", "Stale", "Refused"],
		)?;

		for Rail in &Each.Rails {
			S!(Guard(
				Rail.contains('='),

				format!(
					"flow projection `{}` rail `{Rail}` is not Rail=State",

					Each.ID
				)
			));
		}

		Operational::Seal::Sealed(
			"flow projection",

			&Each.ID,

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

	Operational::Seal::Digest(&[
		&Each.ID,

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
		Digest:String::new(),

		ID:Id_Of("ControlFlow/Boot.Advance", "Desktop"),

		Output_Digest:String::from("pending"),

		Output_Kind:String::from("Token"),

		Rails:vec![
			String::from("Rail/Capability.TauriIPC=On"),

			String::from("Rail/Feature.Telemetry.Marks=On"),

			String::from("Rail/Policy.Catch=On"),
		],

		Selection:String::from("Desktop"),

		Status:String::from("Stale"),

		Template:String::from("ControlFlow/Boot.Advance"),
	};

	Row.Digest = Digest_For(&Row);

	vec![Row]
}
