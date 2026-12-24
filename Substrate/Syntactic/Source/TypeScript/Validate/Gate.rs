//! # Syntactic::TypeScript::Validate::Gate: Gate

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

/// Type-check one generated script and refuse every tsrs error with structured
/// diagnostics filtered to the generated file.
///
/// # Errors
///
/// Returns `Err` with the label and every structured error diagnostic for the
/// generated file when the compiler reports an error or a non-success status,
/// and when the checker cannot run.
pub fn Fn(Label:&str, Source:&str, Path:&Path) -> Result<(), String> {
	let Arguments = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
		"--skipLibCheck".to_string(),
		"--target".to_string(),
		"esnext".to_string(),
		"--module".to_string(),
		"esnext".to_string(),
		"--moduleResolution".to_string(),
		"bundler".to_string(),
		"--jsx".to_string(),
		"preserve".to_string(),
		"--ignoreConfig".to_string(),
	];

	let Report = Run_Overlay(Source, Path, Arguments)
		.map_err(|Cause| format!("{Label}: tsrs type-check failed: {Cause}"))?;

	let Name = Path
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or_default()
		.to_string();

	let Failures:Vec<String> = Report
		.Diagnostics
		.iter()
		.filter(|Each| {
			Each.Severity == "error"
				&& (Each.Path.is_empty()
					|| Each.Path == Name
					|| Path::new(&Each.Path)
						.file_name()
						.and_then(|Each| Each.to_str())
						== Some(Name.as_str()))
		})
		.map(|Each| {
			format!(
				"{} {}:{}:{}: {}",
				Each.Code, Each.Path, Each.Line, Each.Column, Each.Message
			)
		})
		.collect();

	if Failures.is_empty() && Report.Status == 0 {
		return Ok(());
	}

	if Failures.is_empty() {
		let Output = Report.Output.trim();

		let Detail = match Output.is_empty() {
			true => String::new(),

			false => format!(": {Output}"),
		};

		return Err(format!(
			"{Label}: tsrs type-check failed: status {} with {} error(s) \
			 outside `{Name}`{Detail}",
			Report.Status, Report.Errors
		));
	}

	Err(format!(
		"{Label}: tsrs type-check failed: {} error(s): {}",
		Failures.len(),
		Failures.join("; ")
	))
}
