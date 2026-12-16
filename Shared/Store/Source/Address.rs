//! # Store::Address: where an artefact lives, said once
//!
//! ## What this is
//!
//! One convention for an artefact's address: **relative to the Land root**,
//! with `/` separators - `Element/Rest/Target/Microsoft/VSCode`, never
//! `../Rest/...`.
//!
//! ## Why it exists
//!
//! A record is read by a consumer that did not run where the producer ran.
//! Measured 2026-12-15: `Rest` published `../Rest/Target/Microsoft/VSCode`
//! (relative to `Element/Output`) while `Sky` published `Target` (relative to
//! `Element/Sky`). Both named real trees, yet neither could be resolved by
//! anyone else: the digest was evidence, but the address was not locatable -
//! half a record.
//!
//! ## What it refuses
//!
//! - An address outside the Land root: a record pointing out of the workspace
//!   is refused by name rather than recorded, because a consumer resolving it
//!   would read bytes the workspace does not own.
//! - An empty address, or one naming the root itself: neither names an
//!   artefact.
//! - A store with no Land root above it falls back to the store's own
//!   directory; that is what keeps a scratch store and its tree self-contained
//!   in tests.

use std::path::{Component, Path, PathBuf};

/// The Land root for one store: the nearest ancestor holding `Element` and
/// `Shared`.
pub fn Root(Store:&Path) -> Result<PathBuf, String> {

	let Absolute = Absolute(Store)?;

	let Start = Absolute
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| Absolute.clone());

	for Each in Start.ancestors() {
		if Each.join("Element").is_dir() && Each.join("Shared").is_dir() {
			return Ok(Each.to_path_buf());
		}
	}

	// A store outside the workspace - a test fixture, a scratch store - is its
	// own the fixture's tree sits beside its store, which is the same relation
	// the real workspace has, one level deeper.
	Ok(Start)
}

/// Resolve one address to an absolute path and its repo-relative text.
///
/// The absolute path is what the digest reads; the relative text is what the
/// record stores. One resolution, so writer and reader cannot disagree about
/// which of the two a record means.
pub fn Resolve(Store:&Path, At:&str) -> Result<(PathBuf, String), String> {

	if At.is_empty() {
		return Err(String::from("an artefact address cannot be empty"));
	}

	let Root = Root(Store)?;

	let Target = Absolute(Path::new(At))?;

	let Relative = Target.strip_prefix(&Root).map_err(|_| {
		format!(
			"artefact address `{At}` resolves to `{}`, outside the Land root \
			 `{}`: records carry repo-relative addresses",
			Target.display(),

			Root.display()
		)
	})?;

	let Text = Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect::<Vec<_>>()
		.join("/");

	if Text.is_empty() {
		return Err(format!(
			"artefact address `{At}` names the Land root itself, not an \
			 artefact inside it"
		));
	}

	Ok((Target, Text))
}

/// Locate a **stored** repo-relative address from wherever the reader runs.
///
/// The counterpart of `Resolve`: `Resolve` turns what a producer passed into
/// the relative text a record stores, and `Locate` turns that text back into a
/// path. A stored address is resolved against the Land root, never against the
/// reader's working directory - the reader is another Element, running
/// somewhere else.
pub fn Locate(Store:&Path, Relative:&str) -> Result<PathBuf, String> {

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

	Ok(Absolute(&Root.join(One))?)
}

/// Make a path absolute and lexically normal, without touching the filesystem.
///
/// Lexical rather than `canonicalize`: the store and the artefact must be
/// resolved by the same rule even when the artefact does not exist yet (the
/// refusal for an absent address belongs to `Digest`), and a symlink resolved
/// on one side only would give one tree two names.
fn Absolute(One:&Path) -> Result<PathBuf, String> {

	let Joined = if One.is_absolute() {
		One.to_path_buf()
	} else {
		std::env::current_dir()
			.map_err(|Each| {
				format!(
					"cannot resolve `{}` against the working directory: {Each}",

					One.display()
				)
			})?
			.join(One)
	};

	let mut Out = PathBuf::new();

	for Each in Joined.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Ok(Out)
}
