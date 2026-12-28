//! # Syntactic::TypeScript::Validate::Diagnostic: Diagnostic

/// One diagnostic reported by `tsrs`.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The file the diagnostic points at.
	pub Path:String,

	/// One-based line.
	pub Line:usize,

	/// One-based column.
	pub Column:usize,

	/// The diagnostic code, `TS` followed by digits.
	pub Code:String,

	/// `error`, `warning`, `suggestion` or `message`.
	pub Severity:String,

	/// The diagnostic text.
	pub Message:String,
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
