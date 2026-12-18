//! # Store::Probe: a telemetry point a rail turns on or off
//!
//! ## What this is
//!
//! `Probe` rows: `{ Id, Template, Point, Tag, Rail }` - one observation point
//! (`performance.mark`, a dev log, a span) inside a control-flow template,
//! gated by a rail. `Tag` is derived from the template and point, never
//! concatenated at the call site.
//!
//! ## Why it exists
//!
//! Telemetry points used to be `performance.mark("..." + Phase + ":sent")`
//! branches inside emitted code. As rows, the projection emits a mark only
//! when its rail is `On`, and a build with telemetry off carries neither the
//! mark nor its tag string; `No_Branch_In_Output` and the manifest prove it.
//!
//! ## What it refuses
//!
//! - A probe without an id, template, point, tag or rail.

Family! {

	Probe,

	Schema: "Land.Knowledge.Probe/dev",

	Table: Probe,

	Title: "Probes",

	Projection: "probes",

	Keys: Summary,

	Fields {
		/// Stable probe id (`Boot.Advance.Sent`, ...).
		Id: String,

		/// The control-flow template the probe sits in.
		Template: String,

		/// The step or point inside the template.
		Point: String,

		/// The mark tag, derived from the template and point.
		Tag: String,

		/// The rail that gates the probe (`Rail/Feature/...`).
		Rail: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		for (Field, Value) in [
			("Id", &Each.Id),

			("Template", &Each.Template),

			("Point", &Each.Point),

			("Tag", &Each.Tag),

			("Rail", &Each.Rail),
		] {
			if Value.is_empty() {
				return Err(format!("a probe needs a {Field}"));
			}
		}

		Ok(())
	},

	Message: "every probe names its id, template, point, tag and rail",
}
