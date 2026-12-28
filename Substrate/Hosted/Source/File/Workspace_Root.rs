//! # Hosted::File::Workspace_Root: nearest Cargo workspace ancestor
//!
//! ## Contract
//!
//! - `Fn(<Start>) -> Option<PathBuf>`: returns the nearest ancestor of `Start`
//!   (including `Start` itself) whose `Cargo.toml` contains a line whose
//!   trimmed text is exactly `[workspace]`, or `None` when no ancestor declares
//!   a workspace.
//! - `MUST` treat unreadable or missing `Cargo.toml` files as absent
//!   (mechanism: ignored `read_to_string` errors).
//!
//! ## Limits
//!
//! - Reads only the literal `[workspace]` line; it does not parse TOML, follow
//!   `package.workspace` paths or inspect `Cargo.lock`.

use std::path::{Path, PathBuf};

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
pub fn Fn(Start:&Path) -> Option<PathBuf> {

	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Text) = std::fs::read_to_string(Dir.join("Cargo.toml")) {
			if Text.lines().any(|Line| Line.trim() == "[workspace]") {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}
