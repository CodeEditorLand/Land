//! # Syntactic::TypeScript::Parse::Diagnostic: one structured OXC diagnostic Container row
//!
//! ## Contract
//!
//! - One OXC parse diagnostic is a canonical
//!   `Carrier::Container<DiagnosticKind>` row; its typed fields live in `Body`
//!   and its identity is `NoticeID`.
//! - `ParseDiagnostic` stays the row alias (Body is the typed diagnostic body);
//!   no parallel diagnostic record exists.

use Carrier::Define_Container_Kind;

/// Typed body of one OXC parse diagnostic Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The diagnostic message.
	pub Message: String,

	/// `error` or `warning`.
	pub Severity: String,

	/// The optional OXC code.
	pub Code: Option<String>,

	/// The first label's start byte, or `0` when unlabelled.
	pub Start: usize,

	/// The first label's end byte, or `0` when unlabelled.
	pub End: usize,

	/// The optional help text.
	pub Help: Option<String>,
}

Define_Container_Kind!(DiagnosticKind, "TypeScriptParseDiagnostic", Body);

/// One OXC parse diagnostic Container row with its source span.
pub type ParseDiagnostic = Carrier::Container<DiagnosticKind>;
