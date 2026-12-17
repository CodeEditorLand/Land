//! # Factory::Tree: expand one authored tree into an output tree
//!
//! ## What this is
//!
//! Walks a crate's authored source directory, compiles its local `L! { local
//! ... }` blocks, expands every `.rs` file through `Expand` and copies every
//! other file byte for byte into the output tree, mirroring relative paths.
//!
//! ## Why it exists
//!
//! A Cargo build script calls this through `Factory::Build`: the authored
//! source tree is the Factory language, the output tree (`$OUT_DIR/Factory/`)
//! is ordinary Rust plus the assets `include_str!`/`include_bytes!` beside it
//! need. Cargo and rust-analyzer run build scripts automatically, so no
//! `Expand` command exists.
//!
//! ## What it refuses
//!
//! - A directory or file that cannot be read: returned with the path.
//! - A local lexeme block that does not compile: returned with the path.
//! - An authored file whose expansion fails: returned with the path.

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;
use Lexicon::Table::Table;

use crate::{
	Expand,
	Provider::{Empty, Provider},
};

/// What one expansion pass did.
#[derive(Debug, Default)]
pub struct Summary {
	/// Authored files read (Rust and assets).
	pub Authored:usize,

	/// Output files written or changed.
	pub Changed:usize,

	/// Compile-time expansion records for this pass.
	pub Manifest:crate::Report::Manifest,
}

/// Expand an authored tree into an output tree, mirroring every file.
///
/// `Roots` names the crate root files (`Library.rs`, `Main.rs`, ...): their
/// leading inner attributes and inner doc comments are stripped because
/// `include!` cannot introduce them; the crate's stub file carries them.
pub fn Out(
	Authored:&Path,

	Out:&Path,

	Roots:&[&str],
) -> Result<Summary, String> {
	Out_With(Authored, Out, Roots, &Empty)
}

/// Expand an authored tree with a build-time provider.
pub fn Out_With(
	Authored:&Path,

	Out:&Path,

	Roots:&[&str],

	Provider:&dyn Provider,
) -> Result<Summary, String> {
	let mut Summary = Summary::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(Authored, Authored, &mut Files)?;

	Files.sort();

	let Local = Locals(&Files)?;

	for File in &Files {
		let Relative = File
			.strip_prefix(Authored)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		let Relative_Text = Relative.to_string_lossy().replace('\\', "/");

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

				let Crate_Root = Crate(File);

				let Tables:Vec<Table> =
					Local.get(&Crate_Root).cloned().unwrap_or_default();

				let Expanded = Expand::With(&Source, &Tables, &Text, Provider)?;

				Summary.Manifest.Push(crate::Report::Record::New(
					crate::Report::Word::Expanded,
					"file",
					0,
					Text.as_ref(),
					&Relative_Text,
					"authored",
					&crate::Report::Digest_Of(&Source),
					&crate::Report::Digest_Of(&Expanded),
				));

				let Is_Root = Roots.iter().any(|Each| *Each == Relative_Text);

				match Is_Root {
					true => Strip_Inner(&Expanded).into_bytes(),

					false => Expanded.into_bytes(),
				}
			},

			false => {
				fs::read(File)
					.map_err(|Why| format!("{}: {Why}", File.display()))?
			},
		};

		Summary.Authored += 1;

		let Existing = fs::read(&Target).ok();

		match Existing.as_deref() == Some(Bytes.as_slice()) {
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

/// Remove the leading inner attributes and inner doc comments from a crate
/// root file: `include!` cannot introduce them, so the stub carries them.
fn Strip_Inner(Source:&str) -> String {
	let Bytes = Source.as_bytes();

	let mut Index = 0usize;

	loop {
		while Index < Bytes.len()
			&& matches!(Bytes[Index], b' ' | b'\t' | b'\r' | b'\n')
		{
			Index += 1;
		}

		if Source[Index..].starts_with("//!") {
			while Index < Bytes.len() && Bytes[Index] != b'\n' {
				Index += 1;
			}

			continue;
		}

		if Source[Index..].starts_with("#![") {
			let mut Depth = 0usize;

			while Index < Bytes.len() {
				match Bytes[Index] {
					b'[' => Depth += 1,

					b']' => {
						Depth -= 1;

						Index += 1;

						match Depth == 0 {
							true => break,

							false => continue,
						}
					},

					_ => {},
				}

				Index += 1;
			}

			continue;
		}

		break;
	}

	Source[Index..].to_string()
}

/// Collect every file under `Root` (Rust and assets).
fn Walk(
	Root:&Path,

	Directory:&Path,

	Files:&mut Vec<PathBuf>,
) -> Result<(), String> {
	let Entries = fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	for Entry in Entries {
		let Entry =
			Entry.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		let File_Type = Entry
			.file_type()
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if File_Type.is_symlink() {
			continue;
		}

		if File_Type.is_dir() {
			if matches!(
				Name.as_str(),
				"Dependency"
					| "Target"
					| "target"
					| "Documentation"
					| "node_modules"
					| ".git"
					| "dist"
					| "build"
			) {
				continue;
			}

			Walk(Root, &Path, Files)?;

			continue;
		}

		let _ = Root;

		Files.push(Path);
	}

	Ok(())
}

/// The nearest ancestor directory with a `Cargo.toml`.
fn Crate(File:&Path) -> PathBuf {
	let mut Current = File.parent();

	while let Some(Directory) = Current {
		if Directory.join("Cargo.toml").is_file() {
			return Directory.to_path_buf();
		}

		Current = Directory.parent();
	}

	PathBuf::new()
}

/// Compile the crate's local `L! { local ... }` blocks.
fn Locals(Files:&[PathBuf]) -> Result<BBTreeMap<PathBuf, Vec<Table>>, String> {
	let mut Output:BBTreeMap<PathBuf, Vec<Table>> = BBTreeMap::new();

	for File in Files {
		let Path_Text = File.to_string_lossy();

		let Candidate = Path_Text.ends_with("Template.rs")
			|| Path_Text.ends_with("Lexeme.rs");

		if !Candidate {
			continue;
		}

		let Text = match fs::read_to_string(File) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Text.contains("L!") {
			continue;
		}

		let Tables = crate::Local::Fn(&Text)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		if Tables.is_empty() {
			continue;
		}

		let Crate_Root = Crate(File);

		Output.entry(Crate_Root).or_default().extend(Tables);
	}

	Ok(Output)
}
