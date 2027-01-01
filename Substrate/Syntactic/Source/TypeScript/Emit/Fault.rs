//! # Syntactic::TypeScript::Emit::Fault: what stopped structured emission

pub mod ImplDisplay;

/// What stopped structured emission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitFaultEnum {

	/// An expression did not parse as TypeScript.
	Parse(Vec<Diagnostic>),

	/// JSON serialization refused.
	Serialize(String),

	/// CSS string serialization refused.
	CSS(String),
}

use crate::TypeScript::Parse::Diagnostic::ParseDiagnostic as Diagnostic;
