//! # Constructive::Emit::Settle::Settle_Expanded_Registries: write expanded-only registries

/// Write every expanded-only registry in one pass (the list lives in
/// `Expanded_Registries`). Returns how many files were written.
pub fn Fn(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<usize, String> {

	crate::Registry::Fixpoint::Expanded::Settle_Expanded::Fn(
		Directives,

		Knowledge,

		Dir,

		&super::Expanded_Table::Expanded_Registries(),
	)
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;
