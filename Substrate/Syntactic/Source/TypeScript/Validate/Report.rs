//! # Syntactic::TypeScript::Validate::Report: one type-check report Container row
//!
//! ## Contract
//!
//! - One check report is a canonical `Carrier::Container<ReportKind>` row; its
//!   typed fields live in `Body` and its identity is `NoticeID`.

use Carrier::Define_Container_Kind;

/// Typed body of one type-check report Container row.
#[derive(Debug, Clone, Default)]
pub struct Body {
	/// Every diagnostic, in compiler order.
	pub Diagnostics:
		Vec<crate::TypeScript::Validate::Diagnostic::ValidateDiagnosticRow>,

	/// How many diagnostics are errors.
	pub Errors: usize,

	/// How many diagnostics are warnings.
	pub Warnings: usize,

	/// The compiler's exit status as an `i32`.
	pub Status: i32,

	/// The compiler's text output (warnings, notes; the sink owns
	/// diagnostics).
	pub Output: String,
}

Define_Container_Kind!(ReportKind, "TypeScriptValidateReport", Body);

/// What one check reported as a Container row.
pub type ValidateReportRow = Carrier::Container<ReportKind>;
