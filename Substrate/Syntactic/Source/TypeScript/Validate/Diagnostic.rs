//! # Syntactic::TypeScript::Validate::Diagnostic: one tsrs diagnostic Container row
//!
//! ## Contract
//!
//! - One diagnostic reported by `tsrs` is a canonical
//!   `Carrier::Container<DiagnosticKind>` row; its typed fields live in `Body`
//!   and its identity is `NoticeID`.

use Carrier::Define_Container_Kind;

/// Typed body of one tsrs diagnostic Container row.
#[derive(Debug, Clone)]
pub struct Body {
	/// The file the diagnostic points at.
	pub Path: String,

	/// One-based line.
	pub Line: usize,

	/// One-based column.
	pub Column: usize,

	/// The diagnostic code, `TS` followed by digits.
	pub Code: String,

	/// `error`, `warning`, `suggestion` or `message`.
	pub Severity: String,

	/// The diagnostic text.
	pub Message: String,
}

Define_Container_Kind!(DiagnosticKind, "TypeScriptValidateDiagnostic", Body);

/// One diagnostic reported by `tsrs` as a Container row.
pub type ValidateDiagnosticRow = Carrier::Container<DiagnosticKind>;
