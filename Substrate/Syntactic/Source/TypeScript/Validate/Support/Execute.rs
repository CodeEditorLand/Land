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
	let Status = std::thread::scope(|Scope| {
		let Thread_Arguments = Arguments.clone();

		let Spawned = std::thread::Builder::new()
			.stack_size(64 * 1024 * 1024)
			.spawn_scoped(Scope, move || {
				let Context = tsrs_core::context::Context::default();

				execute::command_line(&Context, Sys, Thread_Arguments).status
					as i32
			});

		match Spawned {
			Ok(Handle) => Handle.join().unwrap_or(-1),

			Err(_) => {
				let Context = tsrs_core::context::Context::default();

				execute::command_line(&Context, Sys, Arguments).status as i32
			},
		}
	});

	let mut Report = Report {
		Diagnostics:match Sys.Diagnostics.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => Vec::new(),
		},

		Output:match Sys.Buffer.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => String::new(),
		},

		Status,

		..Report::default()
	};

	for Each in &Report.Diagnostics {
		match Each.Severity.as_str() {
			"error" => Report.Errors += 1,

			"warning" => Report.Warnings += 1,

			_ => {},
		}
	}

	Report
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
	Capture::Struct as Capture,
	Report::Struct as Report,
	Support::{Arguments::Fn as Arguments, Lock::Const as COMPILER_LOCK},
};
