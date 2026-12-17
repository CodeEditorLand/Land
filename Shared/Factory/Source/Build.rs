//! # Factory::Build: the build-script entry point
//!
//! ## What this is
//!
//! The one call a crate's `build.rs` makes: expand its authored source
//! directory (Factory-language files plus any assets beside them) into
//! `$OUT_DIR/Factory/`, report the authored directory and any provider watch
//! paths to Cargo, and return a summary of what changed.
//!
//! ## Why it exists
//!
//! Cargo already runs build scripts before compilation and rust-analyzer runs
//! them too. Generating into `OUT_DIR` therefore needs no separate `Expand`
//! command: editing an authored file triggers the build script, ordinary Rust
//! lands in `OUT_DIR/Factory/`, and the crate root includes it with
//! `include!(concat!(env!("OUT_DIR"), "/Factory/Library.rs"))`.
//!
//! ## What it refuses
//!
//! - An expansion failure: returned with the authored path.
//! - A provider error: returned with the key name.
//! - A missing authored directory: an empty summary, not an error.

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

	let mut Directives = ::Backplane::Build::Build::New();

	Directives.Watch(&Authored.display().to_string());

	for Each in Provider.Watch() {
		Directives.Watch(&Each);
	}

	Directives.Validate()?;

	for Line in Directives.Lines() {
		println!("{Line}");
	}

	Tree::Out_With(
		Authored,
		&Path::new(Out_Dir).join("Factory"),
		Roots,
		Provider,
	)
}
