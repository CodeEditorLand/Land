//! # Hosted::Watch::Ignore: the shared skip predicate for watch events
//!
//! ## Contract
//!
//! - `Default_Segments`: the default build and metadata segments every watcher
//!   skips (`target`, `Target`, `node_modules`, `.git/objects`, `.git/lfs`,
//!   `.DS_Store`, `dist`, `.next`, `.turbo`, `.astro`, `.parcel-cache`,
//!   `.vite`, `.cache`, `coverage`, `__snapshots__`).
//! - `Fn(Path, Segments) -> bool`: `true` when the slash-normalized path has a
//!   segment/composite needle at a separator boundary; an empty segment list
//!   disables filtering.
//! - `Default(Path) -> bool`: `Fn(Path, Default_Segments)`.
//! - Matching is ASCII case-insensitive on Windows and case-sensitive
//!   elsewhere.
//!
//! ## Limits
//!
//! - Segment matching only: glob excludes stay with `Hosted::Glob` and the
//!   caller's watch options.
//! - `.git/index` and `.git/HEAD` are not ignored; only the listed composite
//!   needles are.

/// The default build and metadata segments skipped by every watcher.
pub const Default_Segments:&[&str] = &[
	"target",
	"Target",
	"node_modules",
	".git/objects",
	".git/lfs",
	".DS_Store",
	"dist",
	".next",
	".turbo",
	".astro",
	".parcel-cache",
	".vite",
	".cache",
	"coverage",
	"__snapshots__",
];

/// Whether `Path` contains one of `Segments` at a separator boundary.
pub fn Fn(Path:&std::path::Path, Segments:&[&str]) -> bool {
	if Segments.is_empty() {
		return false;
	}

	let Raw = Path.to_string_lossy().replace('\\', "/");

	let Trimmed = Raw.trim_matches('/');

	let Candidate = if cfg!(windows) {
		Trimmed.to_ascii_lowercase()
	} else {
		Trimmed.to_string()
	};

	Segments.iter().any(|Each| {
		let Needle = Each.replace('\\', "/");

		let Needle = Needle.trim_matches('/');

		if Needle.is_empty() {
			return false;
		}

		let Needle = if cfg!(windows) {
			Needle.to_ascii_lowercase()
		} else {
			Needle.to_string()
		};

		Candidate == Needle
			|| Candidate.ends_with(&format!("/{Needle}"))
			|| Candidate.contains(&format!("/{Needle}/"))
	})
}

/// Whether `Path` is skipped by the default segments.
pub fn Default(Path:&std::path::Path) -> bool { Fn(Path, Default_Segments) }
