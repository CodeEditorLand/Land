//! # Eliminate::Stage::TypeScript::Analysis::Scan: the effectful spans and identifier references

/// The effectful spans and identifier references of the whole program, scanned
/// once per pass.
pub(in crate::Stage::TypeScript) struct AnalysisScan {
	/// Spans of effectful expressions.
	pub(in crate::Stage::TypeScript) Effects: Vec<Span>,

	/// Every identifier reference with its span.
	pub(in crate::Stage::TypeScript) Names: Vec<(String, Span)>,
}

#[path = "Scan/Visit.rs"]
mod Visit;

use Syntactic::TypeScript::Oxc::Span;
