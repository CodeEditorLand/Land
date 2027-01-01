//! # Syntactic::TypeScript::Parse::Report: structured parse diagnostics

/// One parse report as structured diagnostics.
pub fn Fn(Return: &ParserReturn<'_>) -> Vec<Diagnostic> {
	Diagnostics(&Return.diagnostics)
}

/// Project a diagnostics collection returned by an OXC expression parse.
pub fn Diagnostics(
	Diagnostics: &oxc_diagnostics::Diagnostics,
) -> Vec<Diagnostic> {
	Diagnostics.iter().map(One).collect()
}

/// Project one OXC diagnostic, keeping its first label as a byte span.
pub fn One(Each: &oxc_diagnostics::OxcDiagnostic) -> Diagnostic {
	let (Start, End) = Each
		.labels
		.first()
		.map(|Label| {
			let Start = Label.offset() as usize;

			(Start, Start + Label.len() as usize)
		})
		.unwrap_or((0, 0));

	let Severity = format!("{:?}", Each.severity).to_lowercase();

	Diagnostic::From_Body(
		format!("TypeScriptParseDiagnostic:{Start}:{End}:{Severity}"),
		crate::TypeScript::Parse::Diagnostic::Body {
			Message: Each.message.to_string(),

			Severity,

			Code: Each.code.is_some().then(|| Each.code.to_string()),

			Start,

			End,

			Help: Each.help.as_ref().map(|Each| Each.to_string()),
		},
	)
}

use oxc_parser::ParserReturn;

use crate::TypeScript::Parse::Diagnostic::ParseDiagnostic as Diagnostic;
