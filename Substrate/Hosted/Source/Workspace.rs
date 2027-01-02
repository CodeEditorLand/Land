//! # Hosted::Workspace: root Cargo workspace declarations and the excluded-directory filter
//!
//! ## Contract
//!
//! - `Declaration`: root `[workspace]` path declarations: `Members` and
//!   `Excluded` entries verbatim plus the keys of the
//!   `[workspace.dependencies]` table.
//! - `Parse(Value) -> Result<Declaration, String>`: parses the `[workspace]`
//!   declarations from an already-decoded TOML value and requires a
//!   `[workspace]` table.
//! - `Read(Root) -> Result<Declaration, String>`: reads `Root/Cargo.toml`
//!   through `Hosted::File::Reads::Read`, decodes the TOML and delegates to `Parse`.
//! - `Exclude_List(Root) -> Vec<String>`: the root `[workspace] exclude` paths;
//!   a missing or unparseable manifest yields an empty list.
//! - `Excludes(Excluded, Relative) -> bool`: whether a Land-relative POSIX path
//!   equals or lies below an excluded path at a path boundary.
//! - `Excludes_Path(Root, Excluded, At) -> bool`: the same check for a path
//!   below `Root`.
//! - `Element_Directories(Root) -> Vec<PathBuf>`: sorted non-hidden direct
//!   child directories of `Root/Element` that are not excluded from the Cargo
//!   workspace, enumerated through `Hosted::Walk::Entries`; excluded research
//!   assets such as a retained `Element/Water` tree are skipped by every
//!   Element scanner and template writer.
//! - `MUST` derive exclusion only from the root manifest's `[workspace]
//!   exclude` list; no hard-coded Element name list lives here.
//! - `MUST` treat `Element/Water` as excluding `Element/Water` and every path
//!   below it, never `Element/Waterfall`.
//! - `Root`: the one Land workspace-root ancestor resolver (`pnpm-workspace.yaml`
//!   marker; `MARKER`, `Has_Marker`, `Walk`, `Walk_Where`); `File::Reads::Workspace_Root`
//!   keeps the Cargo `[workspace]` marker for workspace discovery.
//!
//! ## Limits
//!
//! - Path-list matching only; Cargo glob patterns in `exclude` are compared as
//!   literal path segments, matching the topology collector.
//! - Does not walk crates or read member manifests; crate discovery stays in
//!   `Maintain::Build::Resolution::WorkspaceTopology::Collect`.
//! - Reads the manifest at `Root`; callers starting from a nested directory
//!   locate the Land root through `Hosted::Workspace::Root` (Land marker) or the
//!   Cargo workspace root through `Hosted::File::Reads::Workspace_Root`.

/// Root `[workspace]` path declarations.
#[path = "Workspace/Root.rs"]
pub mod Root;

/// Root `[workspace]` path declarations.
pub struct Declaration {
	/// `[workspace] members` entries verbatim.
	pub Members: Vec<String>,

	/// `[workspace] exclude` entries verbatim.
	pub Excluded: Vec<String>,

	/// Keys of the root `[workspace.dependencies]` table.
	pub Dependencies: Vec<String>,
}

/// Parse root `[workspace]` declarations from an already-decoded Cargo manifest
/// value.
pub fn Parse(Value: &toml::Value) -> Result<Declaration, String> {
	let Workspace_Table = Value
		.as_table()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.as_table())
		.ok_or_else(|| String::from("Cargo.toml has no [workspace] table"))?;

	Ok(Declaration {
		Members: String_List(Workspace_Table.get("members")),
		Excluded: String_List(Workspace_Table.get("exclude")),
		Dependencies: Workspace_Table
			.get("dependencies")
			.and_then(|Each| Each.as_table())
			.map(|Each| Each.keys().cloned().collect())
			.unwrap_or_default(),
	})
}

/// Parse the root `Cargo.toml` `[workspace]` members, exclude and dependency
/// keys.
pub fn Read(Root: &Path) -> Result<Declaration, String> {
	let Manifest_Path = Root.join("Cargo.toml");

	let Text = crate::File::Reads::Read::Fn(&Manifest_Path)?;

	let Value: toml::Value = toml::from_str(&Text)
		.map_err(|Why| format!("parse Cargo.toml: {Why}"))?;

	Parse(&Value)
}

/// The root `[workspace] exclude` paths; an absent or unparseable manifest
/// yields an empty list.
pub fn Exclude_List(Root: &Path) -> Vec<String> {
	Read(Root).map(|Declaration| Declaration.Excluded).unwrap_or_default()
}

/// Whether a Land-relative POSIX path equals or lies below an excluded path.
pub fn Excludes(Excluded: &[String], Relative: &str) -> bool {
	let Mutated = crate::Path::Module::Fn(Relative);

	let Normalized = Mutated.trim_end_matches('/');

	if Normalized.is_empty() {
		return false;
	}

	Excluded.iter().any(|Each| {
		let Mutated = crate::Path::Module::Fn(Each);

		let Entry = Mutated.trim_end_matches('/');

		!Entry.is_empty()
			&& (Normalized == Entry
				|| Normalized.starts_with(&format!("{Entry}/")))
	})
}

/// Whether a path below `Root` is excluded from the Cargo workspace.
pub fn Excludes_Path(Root: &Path, Excluded: &[String], At: &Path) -> bool {
	Excludes(Excluded, &crate::Path::Relative_Or::Fn(Root, At))
}

/// Sorted non-hidden direct child directories of `Root/Element` that are not
/// excluded from the Cargo workspace.
pub fn Element_Directories(Root: &Path) -> Vec<PathBuf> {
	let Excluded = Exclude_List(Root);

	let Element_Root = Root.join("Element");

	let mut Directories: Vec<PathBuf> = Vec::new();

	for Each in crate::Walk::Entries::Fn(&Element_Root) {
		if !Each.is_dir() {
			continue;
		}

		let Some(Name) = Each.file_name().and_then(|Name| Name.to_str()) else {
			continue;
		};

		if Name.starts_with('.') {
			continue;
		}

		if Excludes(&Excluded, &format!("Element/{Name}")) {
			continue;
		}

		Directories.push(Each);
	}

	Directories.sort();

	Directories
}

fn String_List(Value: Option<&toml::Value>) -> Vec<String> {
	Value
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default()
}

use std::path::{Path, PathBuf};
