//! # Syntactic::TypeScript::Rewrite::Fault: what stopped an AST-located rewrite

pub mod ImplDisplay;

/// What stopped an AST-located rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RewriteFaultEnum {

	/// The source did not parse.
	Parse(Vec<Diagnostic>),

	/// The collected span edits were refused.
	Refusal(Refusal),

	/// The requested node or specifier was not found.
	Missing(String),

	/// A replacement expression could not be emitted.
	Emit(Emit_Fault),
}

impl From<Emit_Fault> for RewriteFaultEnum {

	fn from(Each:Emit_Fault) -> Self { Self::Emit(Each) }
}

use crate::{
	Text::Patch::Refusal::PatchRefusal as Refusal,
	TypeScript::{
		Emit::Fault::EmitFaultEnum as Emit_Fault,
		Parse::Diagnostic::ParseDiagnostic as Diagnostic,
	},
};
