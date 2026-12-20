//! # Factory::Build: the build-script entry point
//!
//! ## Contract
//!
//! - One call MUST expand a crate's authored source directory into
//!   `$OUT_DIR/Factory/`, report the authored directory and provider watch
//!   paths to Cargo, and return a summary of changes.
//! - An expansion failure MUST return the authored path; a provider error MUST
//!   return the key name; a missing authored directory MUST yield an empty
//!   summary, not an error.
//!
//! ## Limits
//!
//! - Cargo runs build scripts before compilation; ordinary Rust lands in
//!   `OUT_DIR/Factory/`.
//! - No separate `Expand` command.

use std::path::Path;

use crate::{
	Provider::{Empty, Provider},
	Tree,
};

/// Expand one crate's authored source directory into `$OUT_DIR/Factory`.
pub fn Fn(
	Authored_Dir:&str,

	Out_Dir:&str,

	Roots:&[&str],
) -> Result<Tree::Summary, String> {

	With(Authored_Dir, Out_Dir, Roots, &Empty)
}

/// Expand one crate's authored source directory with a build-time provider.
pub fn With(
	Authored_Dir:&str,

	Out_Dir:&str,

	Roots:&[&str],

	Provider:&dyn Provider,
) -> Result<Tree::Summary, String> {

	let Authored = Path::new(Authored_Dir);

	if !Authored.is_dir() {
		return Ok(Tree::Summary::default());
	}

	let mut Directives = Compositional::Build::Build::New();

	Directives.Watch(&Authored.display().to_string());

	for Each in Provider.Watch() {
		Directives.Watch(&Each);
	}

	Directives.Emit()?;

	Tree::Out_With(
		Authored,

		&Path::new(Out_Dir).join("Factory"),

		Roots,

		Provider,
	)
}
