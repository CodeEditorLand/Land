//! # Syntactic::TypeScript::Validate::Support::Execute: Execute

/// Run the compiler once over `Arguments` and collect its report.
pub(in crate::TypeScript::Validate) fn Fn(
	Arguments:Vec<String>,

	CWD:String,

	FS:Arc<dyn FS>,
) -> Report {

	let _Guard = S!(Locked(COMPILER_LOCK));

	let Sys:&'static Capture = Box::leak(Box::new(Capture::New(CWD, FS)));

	// tsrs's worker-pool installs use Rayon's cross-pool wait: on a Maintain
	// Rayon worker that wait lets the worker steal another Maintain job while
	// this guard is held, and that job can re-enter this function and
	// deadlock on COMPILER_LOCK. Run the compiler on a plain scoped thread so
	// the caller blocks in join and tsrs's installs stay on its own pools.
	let Thread_Arguments = Arguments.clone();

	let Status =
		match Hosted::Execution::Spawn::Scoped(64 * 1024 * 1024, move || {
			let Context = tsrs_core::context::Context::default();

			execute::command_line(&Context, Sys, Thread_Arguments).status as i32
		}) {
			Ok(Ok(Code)) => Code,

			Ok(Err(_)) => -1,

			Err(_) => {
				let Context = tsrs_core::context::Context::default();

				execute::command_line(&Context, Sys, Arguments).status as i32
			},
		};

	let Diagnostics = match Sys.Diagnostics.lock() {
		Ok(Each) => Each.clone(),

		Err(_) => Vec::new(),
	};

	let Output = match Sys.Buffer.lock() {
		Ok(Each) => Each.clone(),

		Err(_) => String::new(),
	};

	let mut Errors = 0usize;

	let mut Warnings = 0usize;

	for Each in &Diagnostics {
		match Each.Body.Severity.as_str() {
			"error" => Errors += 1,

			"warning" => Warnings += 1,

			_ => {},
		}
	}

	Report::From_Body(
		String::from("TypeScriptValidateReport"),

		crate::TypeScript::Validate::Report::Body {
			Diagnostics,

			Errors,

			Warnings,

			Status,

			Output,
		},
	)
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
	Capture::ValidateCapture as Capture,
	Report::ValidateReportRow as Report,
	Support::{Arguments::Fn as Arguments, Lock::Const as COMPILER_LOCK},
};
