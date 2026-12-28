//! # Hosted::Watch::Ignore: the shared skip predicate for watch events
//!
//! ## Contract
//!
//! - `Default_Segments`: the default build and metadata segments every watcher
//!   skips (`target`, `Target`, `node_modules`, `.git/objects`, `.git/lfs`,
//!   `.DS_Store`, `dist`, `.next`, `.turbo`, `.astro`, `.parcel-cache`,
//!   `.vite`, `.cache`, `coverage`, `__snapshots__`).
//! - `Fn(Path, Segments: &[&str]) -> bool` and `Fn_Owned(Path, Segments:
//!   &[String]) -> bool`: `true` when the slash-normalized path has a
//!   segment/composite needle at a separator boundary (including the first and
//!   last path segment); an empty segment list disables filtering. Both share
//!   one matcher and never copy the list.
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

	Match(Path, Segments)
}

/// Owned-list counterpart of `Fn` for segment lists resolved at runtime (for
/// example a process-environment override).
pub fn Fn_Owned(Path:&std::path::Path, Segments:&[String]) -> bool {

	Match(Path, Segments)
}

/// Shared boundary matcher over borrowed or owned segment text.
fn Match<S:AsRef<str>>(Path:&std::path::Path, Segments:&[S]) -> bool {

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
		let Each_Text:&str = Each.as_ref();

		let Needle = Each_Text.replace('\\', "/");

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

			|| Candidate.starts_with(&format!("{Needle}/"))

			|| Candidate.contains(&format!("/{Needle}/"))
	})
}

/// Whether `Path` is skipped by the default segments.
pub fn Default(Path:&std::path::Path) -> bool { Fn(Path, Default_Segments) }
