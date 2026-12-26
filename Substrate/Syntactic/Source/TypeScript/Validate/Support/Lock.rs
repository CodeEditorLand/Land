//! # Syntactic::TypeScript::Validate::Support::Lock: Lock

/// Serializes compiler runs: tsrs keeps process-wide state (fast mode, checker
/// history), so two generated-file checks must not overlap in one process.
pub(in crate::TypeScript::Validate) static Const:Mutex<()> = Mutex::new(());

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
