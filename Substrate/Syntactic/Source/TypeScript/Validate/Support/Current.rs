//! # Syntactic::TypeScript::Validate::Support::Current: Current

/// The working directory as a string.
pub(in crate::TypeScript::Validate) fn Fn() -> Result<String, String> {

	Ok(std::env::current_dir()
		.map_err(|Cause| format!("current directory unreadable: {Cause}"))?
		.display()
		.to_string())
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
