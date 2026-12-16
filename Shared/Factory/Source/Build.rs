//! # Factory::Build: the build-script entry point
//!
//! ## What this is
//!
//! The one call a crate's `build.rs` makes: expand its authored source
//! directory (Rust files in the Factory language plus any assets beside them)
//! into `$OUT_DIR/Factory/` and tell Cargo to rerun when that directory
//! changes.
//!
//! ## Why it exists
//!
//! Cargo already runs build scripts before compilation and rust-analyzer runs
//! them too. Generating into `OUT_DIR` therefore needs no `Expand` command:
//! editing an authored Factory file triggers the build script, the ordinary
//! Rust lands in `OUT_DIR/Factory/`, and the crate root includes it with
//! `include!(concat!(env!("OUT_DIR"), "/Factory/Library.rs"))`.
//!
//! ## What it refuses
//!
//! - An expansion failure: returned with the authored path.

use std::path::Path;

use crate::Tree;

/// Expand one crate's authored source directory into `$OUT_DIR/Factory`.
pub fn Fn(
	Authored_Dir:&str,

	Out_Dir:&str,

	Roots:&[&str],
) -> Result<Tree::Summary, String> {
	let Authored = Path::new(Authored_Dir);

	if !Authored.is_dir() {
		return Ok(Tree::Summary::default());
	}

	println!("cargo:rerun-if-changed={}", Authored.display());

	Tree::Out(Authored, &Path::new(Out_Dir).join("Factory"), Roots)
}
