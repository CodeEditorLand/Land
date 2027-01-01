//! # Factory::Build::WithProvider: build-script entry point with a provider
//!
//! ## Contract
//!
//! - `Fn(<Authored_Dir>, <Out_Directory>, <Roots>, <Provider>) ->
//!   Result<Tree::Summary::TreeSummaryRow, String>`: expands one crate's authored
//!   source directory with a build-time provider, reports watch paths to Cargo,
//!   and returns a summary of changes.
//! - A missing authored directory MUST yield an empty summary, not an error.
//!
//! ## Limits
//!
//! - Cargo runs build scripts before compilation; ordinary Rust lands in
//!   `OUT_DIR/Factory/`.

/// Expand one crate's authored source directory with a build-time provider.
pub fn Fn(
	Authored_Dir:&str,

	Out_Directory:&str,

	Roots:&[&str],

	Provider:&dyn Provider::ProviderProvider,
) -> Result<Tree::Summary::TreeSummaryRow, String> {

	let Authored = Path::new(Authored_Dir);

	if !Authored.is_dir() {
		return Ok(Tree::Summary::TreeSummaryRow::default());
	}

	let mut Directives = Compositional::Build::Build::BuildBuild::New();

	Directives.Watch_Existing(&Authored.display().to_string());

	for Each in Provider.Watch() {
		Directives.Watch_Existing(&Each);
	}

	Directives.Emit()?;

	Tree::OutWith::Fn(
		Authored,

		&Path::new(Out_Directory).join("Factory"),

		Roots,

		Provider,
	)
}

use std::path::Path;

use crate::{Provider::Provider, Tree};
