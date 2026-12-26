//! # Syntactic::TypeScript::Validate::Support::Normalise: Normalise

/// Normalise a path the way the compiler's VFS keys it: forward slashes and
/// no leading `./`.
pub(in crate::TypeScript::Validate) fn Fn(Path:&str) -> String {

	let mut Out = Path.replace('\\', "/");

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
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
