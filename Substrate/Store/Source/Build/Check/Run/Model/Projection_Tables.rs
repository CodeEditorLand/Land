//! # LibraryStore::Build::Check::Run::Model::Projection_Tables: generated model tables are well formed
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: walks the Element and
//!   Store `Model/*.md` files and reports `Projection_Tables` at `path:line`
//!   when a table row's unescaped pipe count differs from its header's.
//! - `MUST` keep the file order of the walk (mechanism: rayon `par_iter` plus
//!   ordered `collect`).
//!
//! ## Limits
//!
//! - Counts `|` outside backslash escapes; not a Markdown parse.

/// Generated model tables are well formed.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	if let Some(Root) = S!(Parented(Store)) {
		let mut Files:Vec<std::path::PathBuf> = Vec::new();

		for Dir in ["Element", "Substrate/Store/Model"] {
			let Base = Root.join(Dir);

			if Dir == "Element" {
				if let Ok(Entries) = std::fs::read_dir(&Base) {
					for Entry in Entries.flatten() {
						let Model = Entry.path().join("Model");

						if let Ok(Files_In) = std::fs::read_dir(&Model) {
							for File in Files_In.flatten() {
								if File
									.path()
									.extension()
									.is_some_and(|Each| Each == "md")
								{
									Files.push(File.path());
								}
							}
						}
					}
				}
			} else if let Ok(Files_In) = std::fs::read_dir(&Base) {
				for File in Files_In.flatten() {
					if File.path().extension().is_some_and(|Each| Each == "md")
					{
						Files.push(File.path());
					}
				}
			}
		}

		Files.sort();

		// Every model file is its own read and line scan, so the checks run on
		// rayon's pool and the diagnostics are collected in file order, which
		// is the order a sequential pass produced.
		let Checked:Vec<Vec<Diagnostic>> = Files
			.par_iter()
			.map(|File:&std::path::PathBuf| -> Vec<Diagnostic> {
				let mut Found:Vec<Diagnostic> = Vec::new();

				let Ok(Text) = std::fs::read_to_string(File) else {
					return Found;
				};

				let Count = |Line:&str| -> usize {
					let mut Total = 0usize;

					let mut Escaped = false;

					for Char in Line.chars() {
						if Escaped {
							Escaped = false;

							continue;
						}

						if Char == '\\' {
							Escaped = true;
						} else if Char == '|' {
							Total += 1;
						}
					}

					Total
				};

				let mut Expected:Option<usize> = None;

				for (Index, Line) in Text.lines().enumerate() {
					if !Line.starts_with('|') {
						continue;
					}

					let Pipes = Count(Line);

					match Expected {
						None => Expected = Some(Pipes),

						Some(Want) if Pipes != Want => {
							Found.push(One(
								"Projection_Tables",
								&format!(
									"{}:{}",
									Spatial::Path::Relative_Or::Fn(&Root, File),
									Index + 1
								),
								"Error",
								&format!(
									"table row has {Pipes} unescaped pipes, \
									 header has {Want}"
								),
							));
						},

						_ => {},
					}
				}

				Found
			})
			.collect();

		for Each in Checked {
			Out.extend(Each);
		}
	}

	Ok(Out)
}

use std::path::Path;

use rayon::prelude::*;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
