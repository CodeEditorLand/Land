//! # Constructive::Emit::Cfg::Emit_Route_Registration: emit route registration from the store

/// Emit the route registration from the stored route rows and active rails.
pub fn Fn(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<(), String> {

	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Rows = Vec::new();

	let mut Capabilities = Vec::new();

	let mut Rails = Vec::new();

	if Knowledge.is_file() {
		match Store::Foundation::Snapshot::Emit_Load_Optional::Fn(Knowledge)? {
			Some(Snapshot) => {
				Rows = Snapshot.Routes;

				Capabilities = Snapshot.Capabilities;

				let Existing = Snapshot.Rails;

				let Active = Snapshot.Active;

				let Compositions = Snapshot.Compositions;

				Rails = if Compositions
					.iter()
					.any(|Each| Each.ID == Active.Composition)

				{
					Store::Flow::Rail::Reduce::Fn(
						&Capabilities,

						&Compositions,

						&Rows,

						&Active.Composition,

						&Existing,
					)?
					.0
				} else {
					Directives.Warn(&format!(
						"composition `{}` is absent from Knowledge.redb; \
						 keeping stored rails",
						Active.Composition
					));

					Existing
				};
			},

			None => {
				Directives.Warn(
					"Knowledge.redb has no `Active` selection row (unseeded \
					 store); emitting route registration from compiled-in \
					 defaults",
				);
			},
		}
	}

	crate::Registry::Output::Write::Fn(
		"Routes.rs",

		&Store::Build::Emit::Route_Registration_For::Fn(
			&Rails,

			&Rows,

			&Capabilities,
		)?,

		Dir,
	)?;

	Ok(())
}

use std::path::Path;

use Compositional::Build::Build::Struct as Build;
