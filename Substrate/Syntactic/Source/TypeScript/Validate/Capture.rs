//! # Syntactic::TypeScript::Validate::Capture: Capture

pub mod ImplSystem;

pub mod New;

/// A `System` that keeps everything the compiler writes in a buffer and
/// receives every diagnostic through the compiler's structured sink.
pub(in crate::TypeScript::Validate) struct ValidateCapture {
	/// The accumulated writes from `write` and `write_error`.
	pub(in crate::TypeScript::Validate) Buffer: Arc<Mutex<String>>,

	/// The diagnostics collected by the sink, in arrival order.
	pub(in crate::TypeScript::Validate) Diagnostics:
		Arc<Mutex<Vec<Diagnostic>>>,

	/// The structured sink handed to the compiler.
	Sink: Box<dyn Fn(P<Compiler_Diagnostic>) + Sync>,

	/// The virtual filesystem the compiler reads through.
	FS: Arc<dyn FS>,

	/// The bundled default library path reported to the compiler.
	Library: String,

	/// The working directory reported to the compiler.
	CWD: String,

	/// When this capture system was created, for `since_start`.
	Start: Instant,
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
	Fn::Fn,
};
