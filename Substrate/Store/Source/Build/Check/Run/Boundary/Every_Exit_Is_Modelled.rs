//! # LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled: every exit-shaped call resolves to a Terminal row
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans the Mountain,
//!   Cocoon and SideCar source (`rs`, `ts`) for exit-shaped calls and reports
//!   each `path:line` not named by a `Terminal` row's `Trigger` as
//!   `Every_Exit_Is_Modelled`.
//! - `Is_Exit_Shaped(<Line>) -> bool`: reports whether one source line carries
//!   one of the fixed exit-shaped call patterns.
//! - `MUST` skip `Binary/Shutdown/Exit.rs`, `/Generated/` paths and comment
//!   lines.
//!
//! ## Limits
//!
//! - Line scan, not a parse; the patterns are the fixed list in this file.

/// The fixed exit-shaped call patterns this line scan recognises.
const Patterns:[&str; 9] = [
	"process::exit(",

	"process.exit(",

	"ApplicationHandle.exit(",

	"app_handle.exit(",

	"app_handle_clone.exit(",

	"ExitRequested",

	"start_kill(",

	"expect(\"FATAL",

	"Shutdown::Exit::Fn(",
];

/// Whether one source line carries an exit-shaped call pattern.
pub fn Is_Exit_Shaped(Line:&str) -> bool {

	Patterns.iter().any(|Each| Line.contains(*Each))
}

/// Every exit-shaped call resolves to a Terminal row.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	let Terminals = S!(crate::Lifecycle::Terminal::Read(Store) |> Default);

	if let Some(Root) = S!(Parented(Store)) {
		for Element in [
			"Element/Mountain/Configuration/Source",

			"Element/Cocoon/Source",

			"Element/SideCar/Configuration/Source",
		] {
			let Files =
				Hosted::Walk::FilesAny::Fn(&Root.join(Element), &["rs", "ts"]);

			// Every source file is its own read and line scan, so the checks
			// run on rayon's pool and the diagnostics are collected in walk
			// order.
			let Checked:Vec<Vec<Diagnostic>> = Files
				.par_iter()
				.map(|File:&std::path::PathBuf| -> Vec<Diagnostic> {
					let mut Found:Vec<Diagnostic> = Vec::new();

					let Ok(Text) = Hosted::Scan::File::Text(File) else {
						return Found;
					};

					let Relative = Spatial::Path::Relative_Or::Fn(&Root, File);

					if Relative.ends_with("Binary/Shutdown/Exit.rs") {
						return Found;
					}

					// Generated tables carry trigger paths as string data; they
					// are not executable exit sites and must not self-match.
					if Relative.contains("/Generated/") {
						return Found;
					}

					for (Index, Line) in Text.lines().enumerate() {
						if Line.trim_start().starts_with("//") {
							continue;
						}

						if Is_Exit_Shaped(Line) {
							let At = format!("{}:{}", Relative, Index + 1);

							if !Terminals.iter().any(|Each| Each.Trigger == At)

							{
								Found.push(One(
									"Every_Exit_Is_Modelled",

									&At,

									"Error",

									"exit boundary is not modelled: add a \
									 Terminal row with this trigger",
								));
							}
						}
					}

					Found
				})
				.collect();

			for Each in Checked {
				Out.extend(Each);
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use rayon::prelude::*;

use super::super::super::{Diagnostic::CheckDiagnostic as Diagnostic, One::Fn as One};
