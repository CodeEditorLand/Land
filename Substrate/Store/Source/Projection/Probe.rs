//! # LibraryStore::Projection::Probe: a telemetry point a rail turns on or off
//!
//! ## Contract
//!
//! - `Probe` rows `{ ID, Template, Point, Tag, Rail }` MUST record one
//!   observation point inside a control-flow template, gated by a rail.
//! - `Tag` MUST be derived from template and point, never concatenated at the
//!   call site.
//! - A probe without an id, template, point, tag or rail MUST be refused.
//!
//! ## Limits
//!
//! - Projection emits a mark only when its rail is `On`; telemetry-off builds
//!   carry neither mark nor tag string.
//! - No branch in emitted output.

Family! {

	Probe,

	Schema: "Land.Knowledge.Probe/dev",

	Table: Tabular::Storage::Table::Host::Surface::Probe::Const,

	Title: "Probes",

	Projection: "probes",

	Key_Mode: Summary,

	Field {
		/// Stable probe id (`Boot.Advance.Sent`, ...).
		ID: String,

		/// The control-flow template the probe sits in.
		Template: String,

		/// The step or point inside the template.
		Point: String,

		/// The mark tag, derived from the template and point.
		Tag: String,

		/// The rail that gates the probe (`Rail/Feature/...`).
		Rail: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a probe",

			&[
				("Id", &Each.ID),

				("Template", &Each.Template),

				("Point", &Each.Point),

				("Tag", &Each.Tag),

				("Rail", &Each.Rail),
			],
		)?;

		Ok(())
	},

	Message: "every probe names its id, template, point, tag and rail",
}
