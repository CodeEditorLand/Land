//! # Constructive::Emit::Settle::Settle_Registries: settle the full registry set

/// Fold, expand, fold the registry set until it settles (the loop lives in
/// `Registry::Fixpoint::Settle::Fn`), then write the templates into `Dir` and
/// the expanded forms into `Target`. Returns the number of passes the
/// settlement took.
pub fn Fn(
	Directives:&mut Build,

	Knowledge:&Path,

	Dir:Option<&Path>,
) -> Result<usize, String> {

	crate::Registry::Fixpoint::Settle::Fn(
		Directives,

		Knowledge,

		Dir,

		&super::Table::Registries(),
	)
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;
