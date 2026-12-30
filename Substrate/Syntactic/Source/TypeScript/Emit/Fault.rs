//! # Syntactic::TypeScript::Emit::Fault: what stopped structured emission

pub mod ImplDisplay;

/// What stopped structured emission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// An expression did not parse as TypeScript.
	Parse(Vec<Diagnostic>),

	/// JSON serialization refused.
	Serialize(String),

	/// CSS string serialization refused.
	CSS(String),
}

use crate::TypeScript::Parse::Diagnostic::Struct as Diagnostic;
