//! # Syntactic::TypeScript::Validate::Capture::New: New

impl super::ValidateCapture {
	/// Build the capture system for one compiler run in `CWD` over `FS`.
	pub(in crate::TypeScript::Validate) fn New(
		CWD: String,

		FS: Arc<dyn FS>,
	) -> Self {
		let Diagnostics: Arc<Mutex<Vec<Diagnostic>>> =
			Arc::new(Mutex::new(Vec::new()));

		let Collected = Arc::clone(&Diagnostics);

		Self {
			Buffer: Arc::new(Mutex::new(String::new())),

			CWD,

			Diagnostics,

			FS,

			Library: bundled::default_lib_path(),

			Sink: Box::new(move |Each: P<Compiler_Diagnostic>| {
				match Collected.lock() {
					Ok(mut List) => List.push(Convert(&Each)),

					Err(_) => {},
				}
			}),

			Start: Hosted::Time::System_Clock::System_Clock::Instant_Now(),
		}
	}
}

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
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
	Diagnostic::ValidateDiagnosticRow as Diagnostic,
	Support::Convert::Fn as Convert,
};
