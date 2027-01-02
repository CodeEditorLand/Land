//! # Hosted::Cache::Shared: one worktree-independent shared cache root
//!
//! ## Contract
//!
//! - `Root(Root) -> PathBuf`: the shared cache base directory for the checkout
//!   that owns `Root`: `<Shared_Workspace>/Target/build-reactor`.
//!   `Shared_Workspace` is the workspace root `Hosted::File::Reads::Workspace_Root`
//!   resolves from `Root` (falling back to `Root` itself when no ancestor
//!   declares a `[workspace]`), replaced by the main checkout root when that
//!   workspace is a linked git worktree: a `.git` file carrying a `gitdir:`
//!   pointer whose `commondir` names the main repository's `.git` directory.
//! - `LAND_SHARED_CACHE` (typed `ReadLandSharedCache`) overrides the base: an
//!   absolute path wins, a relative path resolves against the shared workspace
//!   root so every worktree of the checkout resolves the same directory; an
//!   unset or empty value keeps the default.
//! - `MUST` never create directories and never run git; it only reads
//!   `Cargo.toml`, `.git` and `commondir` metadata.
//!
//! ## Limits
//!
//! - A checkout that is neither a git worktree nor carries a `commondir`
//!   pointer shares within its own workspace root only.
//! - The override is a location, not an identity: stage identities exclude
//!   cache location variables from `Configuration_Digest`.

/// The shared cache base directory for the checkout that owns `Root`.
pub fn Root(Root: &Path) -> PathBuf {
	let Workspace = crate::File::Reads::Workspace_Root::Fn(Root)
		.unwrap_or_else(|| Root.to_path_buf());

	let Shared =
		Main_Workspace(&Workspace).unwrap_or_else(|| Workspace.clone());

	let Shared = crate::File::Reads::Canonical::Fn(&Shared);

	match crate::Environment::Typed::ReadLandSharedCache() {
		Some(Explicit) if !Explicit.trim().is_empty() => {
			Join(&Shared, Explicit.trim())
		},

		_ => Shared.join("Target").join("build-reactor"),
	}
}

/// Join a pointer path against `Base` unless it is already absolute.
fn Join(Base: &Path, Value: &str) -> PathBuf {
	let Given = PathBuf::from(Value);

	if Given.is_absolute() { Given } else { Base.join(Given) }
}

/// The main checkout root for a linked git worktree, or `None` when
/// `Workspace` is not a linked worktree with a readable pointer.
fn Main_Workspace(Workspace: &Path) -> Option<PathBuf> {
	let Dot_Git = Workspace.join(".git");

	let Meta = std::fs::metadata(&Dot_Git).ok()?;

	if Meta.is_dir() {
		return Some(Workspace.to_path_buf());
	}

	if !Meta.is_file() {
		return None;
	}

	let Text = crate::Scan::File::Text(&Dot_Git).ok()?;

	let Pointer = Text.lines().find_map(|Line| {
		Line.trim().strip_prefix("gitdir:").map(|Rest| Rest.trim().to_string())
	})?;

	let Git_Dir = Join(Workspace, &Pointer);

	let Common = match crate::Scan::File::Text(&Git_Dir.join("commondir")) {
		Ok(Text) if !Text.trim().is_empty() => Join(&Git_Dir, Text.trim()),

		_ => {
			let Parent = Git_Dir.parent()?;

			if Parent.file_name().and_then(|Each| Each.to_str())
				!= Some("worktrees")
			{
				return None;
			}

			Parent.parent()?.to_path_buf()
		},
	};

	let Common = crate::File::Reads::Canonical::Fn(&Common);

	if Common.file_name().and_then(|Each| Each.to_str()) == Some(".git") {
		Common.parent().map(Path::to_path_buf)
	} else {
		None
	}
}

use std::path::{Path, PathBuf};
