//! # Tabular::Storage::Address::Locate: Locate

use std::path::{Component, Path, PathBuf};

use crate::Storage::Address::Root::Fn as Root;
use crate::Storage::Address::Absolute::Fn as Absolute;

/// Locate a **stored** repo-relative address from wherever the reader runs.
///
/// The counterpart of `Resolve`: `Resolve` turns what a producer passed into
/// the relative text a record stores, and `Locate` turns that text back into a
/// path. A stored address is resolved against the Land root, never against the
/// reader's working directory - the reader is another Element, running
/// somewhere else.
pub fn Fn(Store:&Path, Relative:&str) -> Result<PathBuf, String> {
	if Relative.is_empty() {
		return Err(String::from("a record carries no address"));
	}

	let Root = Root(Store)?;

	let One = Path::new(Relative);

	// A stored address is repo-relative by contract. An absolute path or a `..`
	// segment is a record this build cannot trust, and resolving it would read
	// bytes outside the workspace.
	if One.is_absolute()
		|| One.components().any(|Each| {
			matches!(
				Each,
				Component::ParentDir
					| Component::RootDir
					| Component::Prefix(_)
			)
		}) {
		return Err(format!(
			"stored address `{Relative}` is not repo-relative: records carry \
			 paths inside the Land root"
		));
	}

	if One.components().all(|Each| matches!(Each, Component::CurDir)) {
		return Err(format!(
			"stored address `{Relative}` names the Land root itself, not an \
			 artefact inside it"
		));
	}

	Ok(Absolute(&Root.join(One))?)
}
