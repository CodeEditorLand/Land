//! # Syntactic::TypeScript::Validate::Text: Text

/// Type-check a script text as if it were the file at `Path`, in memory: the
/// text is overlaid on the filesystem through `wrapvfs`, so no file is
/// written. The overlay also reports the path as existing, so a generated file
/// that has not been written yet can be checked.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read.
pub fn Fn(
	Source:&str,

	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Report, String> {
	let mut Arguments = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
	];

	match Fast {
		true => Arguments.push("--fast".to_string()),

		false => {},
	}

	match SkipLibCheck {
		true => Arguments.push("--skipLibCheck".to_string()),

		false => {},
	}

	Arguments.push("--ignoreConfig".to_string());

	Run_Overlay(Source, Path, Arguments)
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

use crate::TypeScript::Validate::Report::Struct as Report;
use crate::TypeScript::Validate::Support::Run_Overlay::Fn as Run_Overlay;
use crate::TypeScript::Validate::Support::Arguments::Fn as Arguments;
