//! # Syntactic::TypeScript::Validate::Support::Execute: Execute

/// Run the compiler once over `Arguments` and collect its report.
pub(in crate::TypeScript::Validate) fn Fn(Arguments:Vec<String>, Cwd:String, FS:Arc<dyn FS>) -> Report {
	let _Guard = COMPILER_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

	let Sys:&'static Capture = Box::leak(Box::new(Capture::New(Cwd, FS)));

	let Context = tsrs_core::context::Context::default();

	let Outcome = execute::command_line(&Context, Sys, Arguments);

	let mut Report = Report {
		Diagnostics:match Sys.Diagnostics.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => Vec::new(),
		},

		Output:match Sys.Buffer.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => String::new(),
		},

		Status:Outcome.status as i32,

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

use crate::TypeScript::Validate::Support::Lock::Const as COMPILER_LOCK;
use crate::TypeScript::Validate::Report::Struct as Report;
use crate::TypeScript::Validate::Capture::Struct as Capture;
use crate::TypeScript::Validate::Support::Arguments::Fn as Arguments;
