//! # Syntactic::TypeScript::Validate::Fn: Fn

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

use crate::TypeScript::Validate::Report::Struct as Report;
use crate::TypeScript::Validate::Support::Arguments::Fn as Arguments;
use crate::TypeScript::Validate::Support::Current::Fn as Current;
use crate::TypeScript::Validate::Support::Execute::Fn as Execute;

/// Type-check a script file or a project directory in-process.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read, or when `Path` is
/// a directory without `tsconfig.json`.
pub fn Fn(Path:&Path, Fast:bool, SkipLibCheck:bool) -> Result<Report, String> {
	Ok(Execute(Arguments(Path, Fast, SkipLibCheck)?, Current()?, {
		let Eliminated:Arc<dyn FS> = Arc::new(bundled::wrap_fs(osvfs::fs()));

		Eliminated
	}))
}
