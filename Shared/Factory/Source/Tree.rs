//! # Factory::Tree: expand every authored file under a root
//!
//! ## What this is
//!
//! Walks a directory tree, compiles each crate's local lexemes, and turns
//! every authored `X.factory.rs` file into ordinary `X.rs` beside it. In
//! adopt mode a `.rs` file that still contains a lexeme call is first renamed
//! to `X.factory.rs`; in check mode nothing is written and any stale
//! generated file is named.
//!
//! ## Why it exists
//!
//! One walker serves the one-time migration and the `Maintain Expand` gate:
//! the authored file is the declaration, the generated `.rs` is the compiled
//! ordinary Rust, and a stale generated file is a refusal.
//!
//! ## What it refuses
//!
//! - A directory that cannot be read: returned with the path.
//! - A local lexeme block that does not compile: returned with the path.
//! - A stale generated file in check mode: named at the end.
//! - An authored file whose expansion fails: returned with the path.

use std::fs;
use std::path::{Path, PathBuf};

use syntax::ast::{AstNode, MacroCall};
use syntax::{Edition, SourceFile, SyntaxKind, SyntaxNode};

use Lexicon::Table::Table;

use crate::Expand;

/// What one walk did.
#[derive(Debug, Default)]
pub struct Summary {
	/// Authored `.factory.rs` files read.
	pub Authored:usize,

	/// Generated files written (or stale in check mode).
	pub Changed:usize,

	/// Files renamed from `.rs` to `.factory.rs` in adopt mode.
	pub Adopted:usize,
}

/// Options for one walk.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
	/// Rename `.rs` files with lexeme calls to `.factory.rs` first.
	pub Adopt:bool,

	/// Write nothing; refuse if a generated file differs.
	pub Check:bool,
}

/// Expand every authored file under `Root`.
pub fn Fn(Root:&Path, Options:Options) -> Result<Summary, String> {
	let mut Summary = Summary::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(Root, Root, &mut Files)?;

	Files.sort();

	let Local = Locals(Root, &Files)?;

	if Options.Adopt {
		for File in &Files {
			if File.to_string_lossy().ends_with(".factory.rs")
				|| File.to_string_lossy().contains("/Factory/")
			{
				continue;
			}

			let Text = fs::read_to_string(File).map_err(|Why| {
				format!("{}: {Why}", File.display())
			})?;

			let Crate_Root = Crate(File);

			let Names:Vec<String> = Local
				.get(&Crate_Root)
				.map(|Each| Each.iter().map(|One| Macro_Name(One)).collect())
				.unwrap_or_default();

			match Has_Lexeme(&Text, &Names) {
				true => {
					let Authored = PathBuf::from(format!(
						"{}.factory.rs",
						File.to_string_lossy().trim_end_matches(".rs")
					));

					if Authored.exists() {
						continue;
					}

					fs::rename(File, &Authored).map_err(|Why| {
						format!(
							"{} -> {}: {Why}",
							File.display(),
							Authored.display()
						)
					})?;

					Summary.Adopted += 1;
				},

				false => {},
			}
		}

		Files.clear();

		Walk(Root, Root, &mut Files)?;

		Files.sort();
	}

	let mut Stale:Vec<String> = Vec::new();

	for File in &Files {
		let Path_Text = File.to_string_lossy();

		if !Path_Text.ends_with(".factory.rs")
			&& !Path_Text.contains("/Factory/")
		{
			continue;
		}

		let Source = fs::read_to_string(File).map_err(|Why| {
			format!("{}: {Why}", File.display())
		})?;

		let Crate_Root = Crate(File);

		let Tables:Vec<Table> = Local
			.get(&Crate_Root)
			.cloned()
			.unwrap_or_default();

		let Output = Expand::Fn(&Source, &Tables, &Path_Text)?;

		Summary.Authored += 1;

		let Generated = Generated_Path(File);

		let Existing = fs::read_to_string(&Generated).ok();

		match Existing.as_deref() == Some(Output.as_str()) {
			true => {},

			false => {
				Summary.Changed += 1;

				match Options.Check {
					true => Stale.push(Generated.display().to_string()),

					false => {
						fs::write(&Generated, Output).map_err(|Why| {
							format!("{}: {Why}", Generated.display())
						})?;
					},
				}
			},
		}
	}

	match Stale.is_empty() {
		true => Ok(Summary),

		false => Err(format!(
			"stale generated file(s): {}",
			Stale.join(", ")
		)),
	}
}

/// The macro name of one local table.
fn Macro_Name(Table:&Table) -> String {
	match &Table.Name {
		Some(Each) => Each.clone(),

		None => String::from("T"),
	}
}

/// Where one authored file's generated `.rs` lives.
///
/// A file under a `Factory` directory maps to the sibling `Generated`
/// directory (`Factory/Cocoon/X.rs` -> `Generated/Cocoon/X.rs`); an authored
/// `X.factory.rs` maps to `X.rs` beside it.
fn Generated_Path(File:&Path) -> PathBuf {
	let Text = File.to_string_lossy().to_string();

	match Text.contains("/Factory/") {
		true => {
			let Replaced = Text.replacen("/Factory/", "/Generated/", 1);

			PathBuf::from(Replaced)
		},

		false => {
			PathBuf::from(Text.trim_end_matches(".factory.rs").to_string() + ".rs")
		},
	}
}

/// Collect every `.rs` and `.factory.rs` file under `Root`.
fn Walk(Root:&Path, Directory:&Path, Files:&mut Vec<PathBuf>) -> Result<(), String> {
	let Entries = fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		let File_Type = Entry
			.file_type()
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if File_Type.is_symlink() {
			continue;
		}

		if File_Type.is_dir() {
			if Skip_Dir(Root, &Path, &Name) {
				continue;
			}

			Walk(Root, &Path, Files)?;

			continue;
		}

		if Name.ends_with(".rs") {
			Files.push(Path);
		}
	}

	Ok(())
}

/// Directories the walker never enters.
fn Skip_Dir(Root:&Path, Path:&Path, Name:&str) -> bool {
	if matches!(
		Name,
		"Dependency"
			| "Target"
			| "target"
			| "Documentation"
			| "node_modules"
			| ".git"
			| "dist"
			| "build"
			| "Generated"
	) {
		return true;
	}

	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	let Text = Relative.to_string_lossy();

	if Text.contains("Shared/Factory") || Text.contains("Shared/Lexicon") {
		return true;
	}

	false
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

/// Compile every crate's local `L! { local ... }` blocks.
fn Locals(
	Root:&Path,

	Files:&[PathBuf],
) -> Result<std::collections::BTreeMap<PathBuf, Vec<Table>>, String> {
	let _ = Root;

	let mut Output:std::collections::BTreeMap<PathBuf, Vec<Table>> =
		std::collections::BTreeMap::new();

	for File in Files {
		let Path_Text = File.to_string_lossy();

		let Candidate = Path_Text.ends_with(".factory.rs")
			|| Path_Text.contains("/Factory/")
			|| Path_Text.ends_with("Template.rs")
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

		let Tables = crate::Local::Fn(&Text).map_err(|Why| {
			format!("{}: {Why}", File.display())
		})?;

		if Tables.is_empty() {
			continue;
		}

		let Crate_Root = Crate(File);

		Output.entry(Crate_Root).or_default().extend(Tables);
	}

	Ok(Output)
}

/// Whether the file contains a lexeme macro call (or a local `L!` block).
fn Has_Lexeme(Source:&str, Local:&[String]) -> bool {
	let Parsed = SourceFile::parse(Source, Edition::Edition2024);

	let Tree = Parsed.tree();

	for Node in Tree.syntax().descendants() {
		if Node.kind() == SyntaxKind::MACRO_CALL {
			let Some(Call) = MacroCall::cast(Node.clone()) else {
				continue;
			};

			let Path = match Call.path() {
				Some(Each) => Each.syntax().text().to_string(),

				None => continue,
			};

			let Last = Path.rsplit("::").next().unwrap_or("");

			if Last == "L"
				|| (Last == "T" && (Path == "T" || Path.ends_with("Factory::T")))
				|| Local.iter().any(|Each| Each == Last)
			{
				return true;
			}
		}

		if Node.kind() == SyntaxKind::TOKEN_TREE && Token_Has(&Node, Local) {
			return true;
		}
	}

	false
}

/// Whether a token tree holds a lexeme call as tokens.
fn Token_Has(Node:&SyntaxNode, Local:&[String]) -> bool {
	let Children:Vec<_> = Node.children_with_tokens().collect();

	let mut Index = 0usize;

	while Index < Children.len() {
		match &Children[Index] {
			syntax::NodeOrToken::Node(Inner)
				if Inner.kind() == SyntaxKind::TOKEN_TREE =>
			{
				if Token_Has(Inner, Local) {
					return true;
				}

				Index += 1;
			},

			syntax::NodeOrToken::Token(Token)
				if Token.kind() == SyntaxKind::IDENT =>
			{
				let Name = Token.text().to_string();

				let Is_Lexeme = Name == "T" || Local.iter().any(|Each| Each == &Name);

				if Is_Lexeme {
					let mut Next = Index + 1;

					while let Some(syntax::NodeOrToken::Token(Each)) = Children.get(Next) {
						match Each.kind().is_trivia() {
							true => Next += 1,

							false => break,
						}
					}

					let Bang = matches!(
						Children.get(Next),
						Some(syntax::NodeOrToken::Token(Each)) if Each.kind() == SyntaxKind::BANG
					);

					if Bang {
						let mut After = Next + 1;

						while let Some(syntax::NodeOrToken::Token(Each)) = Children.get(After) {
							match Each.kind().is_trivia() {
								true => After += 1,

								false => break,
							}
						}

						if let Some(syntax::NodeOrToken::Node(Tree)) = Children.get(After) {
							if Tree.kind() == SyntaxKind::TOKEN_TREE {
								return true;
							}
						}
					}
				}

				Index += 1;
			},

			_ => Index += 1,
		}
	}

	false
}
