//! # Environment::Root::Land_Root: Land_Root

/// Discover the Land root: the first ancestor of `CARGO_MANIFEST_DIR` that
/// holds the Land-root marker (`pnpm-workspace.yaml`), falling back to the
/// first ancestor holding `.env.Land` or `.env.Land.Sample`.
pub fn Fn() -> Option<PathBuf> {
	let Manifest = Hosted::Environment::Typed::ReadCargoManifestDirectory()?;

	let Start = PathBuf::from(Manifest);

	if let Some(Root) = Hosted::Workspace::Root::Walk(&Start) {
		return Some(Root);
	}

	for Base in Start.ancestors().take(5) {
		if Base.join(".env.Land").is_file()
			|| Base.join(".env.Land.Sample").is_file()
		{
			return Some(Base.to_path_buf());
		}
	}

	None
}

use std::path::PathBuf;
