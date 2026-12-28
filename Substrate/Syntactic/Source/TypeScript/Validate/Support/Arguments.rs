//! # Syntactic::TypeScript::Validate::Support::Arguments: Arguments

/// The compiler arguments for `Path`.
pub(in crate::TypeScript::Validate) fn Fn(
	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Vec<String>, String> {

	let mut Arguments:Vec<String> = vec![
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

	match Path.is_dir() {
		true => {
			match Path.join("tsconfig.json").is_file() {
				true => {
					Arguments.push("-p".to_string());

					Arguments.push(Path.display().to_string());
				},

				false => {
					return Err(format!(
						"{}: a directory needs a tsconfig.json (-p)",

						Path.display()
					));
				},
			}
		},

		false => {
			Arguments.push("--ignoreConfig".to_string());

			Arguments.push(Path.display().to_string());
		},
	}

	Ok(Arguments)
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
