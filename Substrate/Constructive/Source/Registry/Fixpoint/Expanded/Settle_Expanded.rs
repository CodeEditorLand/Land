//! # Constructive::Registry::Fixpoint::Expanded::Settle_Expanded: write every expanded-only registry

/// Write every expanded-only registry in one pass: render each table's rows
/// and write the file into `Dir` (or `OUT_DIR`). Returns how many were written.
pub fn Fn(
	Directives: &mut Build,

	Knowledge: &Path,

	Dir: Option<&Path>,

	Spec: &[(&'static str, Registry_Render)],
) -> Result<usize, String> {
	Directives.Watch_Existing(&Knowledge.to_string_lossy());

	let mut Written = 0usize;

	for (File, Render) in Spec.iter().copied() {
		Write(File, &Render(Knowledge)?, Dir)?;

		Written += 1;
	}

	Ok(Written)
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;

use super::super::super::{
	Contract::Registry_Render::ContractRegistry_Render as Registry_Render,
	Output::Write::Fn as Write,
};
