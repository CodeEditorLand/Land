//! # LibraryStore::Build::Projector::Discover: discover the Elements from Cargo's own workspace manifest: the members of `<Root>/Cargo.toml` whose crate directory holds a projector-owned

/// Discover the Elements from Cargo's own workspace manifest: the members of
/// `<Root>/Cargo.toml` whose crate directory holds a projector-owned `Model/`.
pub(super) fn Fn(Root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
	let Manifest = Root.join("Cargo.toml");

	let Text =
		S!(Context(Hosted::Scan::File::Text(&Manifest), Manifest.display()))?;

	let Parsed: toml::Value =
		S!(Context(toml::from_str(&Text), Manifest.display()))?;

	let Members = S!(Require(
		Parsed
			.get("workspace")
			.and_then(|Each| Each.get("members"))
			.and_then(|Each| Each.as_array()),
		format!("{}: no [workspace] members", Manifest.display())
	))?;

	let mut Out: Vec<(String, PathBuf)> = Vec::new();

	for Member in Members {
		let Relative = S!(Let_Some(Member.as_str(), Relative, {
			continue;
		}));

		let Trimmed = Relative.trim_end_matches('/');

		if !(Trimmed.starts_with("Element/") || Trimmed == "Substrate/Store") {
			continue;
		}

		let At = Root.join(Trimmed);

		let ModelDir = At.join("Model");

		if !ModelDir.is_dir() {
			continue;
		}

		// Only projector-owned Elements: every Model/*.md stem must name a
		// recipe. Rest's Model is emitted by Rest's own derivation (Schemas,
		// Conditions, Receipts, ...), so it is not picked up here.
		let Owned = std::fs::read_dir(&ModelDir)
			.map(|Entries| {
				Entries.filter_map(|Each| Each.ok()).all(|Each| {
					let Path = Each.path();

					S!(Extension(Path)) != Some("md")
						|| Recipe_Of(&S!(Path.file_stem()
								|> Map(|Each| S!(Each.to_str() |> Default))
								|> Default))
						.is_some()
				})
			})
			.unwrap_or(false);

		if Owned {
			Out.push((
				if Trimmed == "Substrate/Store" {
					String::from("Store")
				} else {
					S!(Or(Trimmed.rsplit('/').next(), Trimmed)).to_string()
				},
				At,
			));
		}
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

use super::*;
