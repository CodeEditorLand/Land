//! # Syntactic::TypeScript::Validate::Support::Convert: Convert

/// Turn one structured compiler diagnostic into a report row.
pub(in crate::TypeScript::Validate) fn Fn(
	Each:&Compiler_Diagnostic,
) -> Diagnostic {

	let Severity = match Each.category() {
		Category::Error => "error",

		Category::Warning => "warning",

		Category::Suggestion => "suggestion",

		Category::Message => "message",
	};

	let (Path, Line, Column) = match Each.file() {
		Some(File) => {
			let Limit = u32::try_from(File.text().len()).unwrap_or(u32::MAX);

			let (Line, Character) =
				tsrs_scanner::get_ecma_line_and_utf16_character_of_position(
					&*File,

					Each.pos().unwrap_or(0).min(Limit),
				);

			(File.file_name().to_string(), Line + 1, Character as usize + 1)
		},

		None => (String::new(), 0, 0),
	};

	let Code = format!("TS{}", Each.code());

	let Message = Each.localize();

	Diagnostic::From_Body(
		format!("TypeScriptValidateDiagnostic:{Code}:{Path}:{Line}:{Column}"),

		crate::TypeScript::Validate::Diagnostic::Body {
			Code,

			Column,

			Line,

			Message,

			Path,

			Severity:Severity.to_string(),
		},
	)
}

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use tsrs_ast::Diagnostic as Compiler_Diagnostic;

use tsrs_core::P;

use tsrs_diagnostics::Category;

use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};

use tsrs_vfs::{FS, FileInfo, FileMode, bundled, osvfs, wrapvfs};

use crate::TypeScript::Validate::Diagnostic::ValidateDiagnosticRow as Diagnostic;
