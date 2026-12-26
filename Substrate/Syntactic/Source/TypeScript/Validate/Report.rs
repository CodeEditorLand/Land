//! # Syntactic::TypeScript::Validate::Report: Report

/// What one check reported.
#[derive(Debug, Clone, Default)]
pub struct Struct {

	/// Every diagnostic, in compiler order.
	pub Diagnostics:Vec<Diagnostic>,

	/// How many diagnostics are errors.
	pub Errors:usize,

	/// How many diagnostics are warnings.
	pub Warnings:usize,

	/// The compiler's exit status as an `i32`.
	pub Status:i32,

	/// The compiler's text output (warnings, notes; the sink owns
	/// diagnostics).
	pub Output:String,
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

use crate::TypeScript::Validate::Diagnostic::Struct as Diagnostic;
