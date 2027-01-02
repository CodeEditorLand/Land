//! # TestSupport::Workspace::Root: Land repository root above a crate manifest directory
//!
//! ## Contract
//!
//! - `Fn(<Manifest_Directory>) -> PathBuf`: walks from the manifest directory up
//!   to the ancestor holding `pnpm-workspace.yaml`; falls back to the manifest
//!   directory joined with `../..`.
//! - With the optional `Hosted` feature the walk delegates to
//!   `Hosted::Workspace::Root::Walk`; the default build mirrors the same
//!   marker walk without depending on Hosted.
//!
//! ## Limits
//!
//! - The caller passes its own `CARGO_MANIFEST_DIR`; this helper reads only the
//!   ancestor manifests, never repository contents.

/// Resolve the Land repository root above the given crate manifest directory.
pub fn Fn(Manifest_Directory: &str) -> PathBuf {
	let Start = Path::new(Manifest_Directory);

	#[cfg(feature = "Hosted")]
	{
		if let Some(Root) = Hosted::Workspace::Root::Walk(Start) {
			return Root;
		}
	}

	Start
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.map(Path::to_path_buf)
		.unwrap_or_else(|| Start.join("../.."))
}

use std::path::{Path, PathBuf};
