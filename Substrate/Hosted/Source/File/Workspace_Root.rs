//! # Hosted::File::Reads::Workspace_Root: nearest Cargo workspace ancestor
//!
//! ## Contract
//!
//! - `Fn(<Start>) -> Option<PathBuf>`: returns the nearest ancestor of `Start`
//!   (including `Start` itself) whose `Cargo.toml` contains a line whose
//!   trimmed text is exactly `[workspace]`, or `None` when no ancestor declares
//!   a workspace.
//! - `MUST` stream each `Cargo.toml` line-by-line in bounded chunks and treat
//!   unreadable, missing or invalid-UTF-8 files as absent (mechanism:
//!   `File::open` + `BufReader::lines`, `Valid` cleared on a line error).
//!
//! ## Limits
//!
//! - Reads only the literal `[workspace]` line; it does not parse TOML, follow
//!   `package.workspace` paths or inspect `Cargo.lock`.

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
pub fn Fn(Start: &Path) -> Option<PathBuf> {
	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Handle) = std::fs::File::open(Dir.join("Cargo.toml")) {
			let mut Found = false;

			let mut Valid = true;

			for Line in std::io::BufReader::new(Handle).lines() {
				match Line {
					Ok(Line) => {
						if Line.trim() == "[workspace]" {
							Found = true;
						}
					},

					Err(_) => {
						Valid = false;

						break;
					},
				}
			}

			if Valid && Found {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}

use std::{
	io::BufRead,
	path::{Path, PathBuf},
};
