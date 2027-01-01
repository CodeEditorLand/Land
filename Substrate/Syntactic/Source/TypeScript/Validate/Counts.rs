//! # Syntactic::TypeScript::Validate::Counts: Counts

/// Error codes and their counts for one script text, or `None` when the
/// checker cannot run. The one validator both
/// `CLI::Eliminate::Process::File::Fn`
/// and `Codegen::Eliminated` hand to the `Eliminate` library.
pub fn Fn(
	Source: &str,

	Path: &Path,
) -> Option<bbtree::unsync::BBTreeMap<String, usize>> {
	match Text(Source, Path, false, true) {
		Ok(Report) => {
			let mut Counts = bbtree::unsync::BBTreeMap::new();

			for Each in &Report.Body.Diagnostics {
				match Each.Body.Severity.as_str() {
					"error" => {
						*Counts
							.entry(Each.Body.Code.clone())
							.or_insert(0usize) += 1;
					},

					_ => {},
				}
			}

			Some(Counts)
		},

		Err(_) => None,
	}
}

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use tsrs_ast::Diagnostic as Compiler_Diagnostic;
use tsrs_core::P;
use tsrs_diagnostics::Category;
use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};
use tsrs_vfs::{FS, FileInfo, FileMode, bundled, osvfs, wrapvfs};

use crate::TypeScript::Validate::{
	Report::ValidateReportRow as Report,
	Text::Fn as Text,
};
