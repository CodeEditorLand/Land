//! # Factory::Tree::OutWith: expand a tree with a provider
//!
//! ## Contract
//!
//! - `Fn(<Authored>, <Out>, <Roots>, <Provider>) -> Result<Summary::TreeSummaryRow,
//!   String>`: expands an authored tree with a build-time provider, mirroring
//!   every file.
//! - An unreadable directory/file, uncompilable local block or failed expansion
//!   MUST be returned with the path.
//!
//! ## Limits
//!
//! - Output is ordinary Rust plus assets in `$OUT_DIR/Factory/`.

/// Expand an authored tree with a build-time provider.
pub fn Fn(
	Authored:&Path,

	Out:&Path,

	Roots:&[&str],

	Provider:&dyn Provider::ProviderProvider,
) -> Result<super::Summary::TreeSummaryRow, String> {

	let mut Summary = super::Summary::TreeSummaryRow::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	super::Walk::Fn(Authored, Authored, &mut Files)?;

	Files.sort();

	let Local = super::Locals::Fn(&Files)?;

	for File in &Files {
		let Relative = File
			.strip_prefix(Authored)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		let Relative_Text =
			Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		let Target = Out.join(Relative);

		if let Some(Parent) = Target.parent() {
			fs::create_dir_all(Parent)
				.map_err(|Why| format!("{}: {Why}", Parent.display()))?;
		}

		let Text = File.to_string_lossy();

		let Bytes = match Text.ends_with(".rs") {
			true => {
				let Source = fs::read_to_string(File)
					.map_err(|Why| format!("{}: {Why}", File.display()))?;

				let Crate_Root = super::Crate::Fn(File);

				let Table:Vec<Table> =
					Local.get(&Crate_Root).cloned().unwrap_or_default();

				let Expanded = crate::Expand::WithProvider::Fn(
					&Source, &Table, &Text, Provider,
				)?;

				Summary.Manifest.Push(crate::Report::Record::New::Fn(
					Evidential::Record::Word::Enum::RecordWord::Expanded,

					"file",

					0,

					Text.as_ref(),

					&Relative_Text,

					"authored",

					&crate::Report::DigestOf::Fn(&Source),

					&crate::Report::DigestOf::Fn(&Expanded),
				));

				match Roots.iter().any(|Each| *Each == Relative_Text) {
					true => super::StripInner::Fn(&Expanded).into_bytes(),

					false => Expanded.into_bytes(),
				}
			},

			false => {
				fs::read(File)
					.map_err(|Why| format!("{}: {Why}", File.display()))?
			},
		};

		Summary.Authored += 1;

		match fs::read(&Target).ok().as_deref() == Some(Bytes.as_slice()) {
			true => {},

			false => {
				Summary.Changed += 1;

				fs::write(&Target, Bytes)
					.map_err(|Why| format!("{}: {Why}", Target.display()))?;
			},
		}
	}

	Summary.Manifest.Check()?;

	Summary.Manifest.Write(&Out.join("Report.tsv"))?;

	Ok(Summary)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use Lexical::Pipeline::Table::PipelineTable as Table;

use crate::Provider::Provider;
