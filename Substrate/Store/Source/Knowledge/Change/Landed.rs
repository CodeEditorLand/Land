//! # LibraryStore::Knowledge::Change::Landed: record one edit with the after digest computed from the file at `Root/Path`

/// Record one edit with the after digest computed from the file at `Root/Path`.
///
/// The reusable helper: any crate or Element in the monorepo calls this after
/// an edit (or its build step does), so the change journal needs no separate
/// digest tool.
pub fn Fn(
	Store: &Path,

	Root: &Path,

	Path: &str,

	Before: &str,

	Predicate: &str,

	Gate: &str,

	Verdict: &str,

	At: &str,
) -> Result<usize, String> {
	let At_Path = Root.join(Path);

	let (After, _) = Hosted::Digest::Stream::Read_Text(&At_Path)
		.map_err(|Why| format!("{}: {Why}", At_Path.display()))?;

	Write(
		Store,
		&[Type {
			After,

			At: At.to_string(),

			Before: Before.to_string(),

			Gate: Gate.to_string(),

			Path: Path.to_string(),

			Predicate: Predicate.to_string(),

			Verdict: Verdict.to_string(),
		}],
	)
}

use super::*;
