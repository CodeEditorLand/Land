//! # Eliminate::Stage::TypeScript::Analysis::Hazards: the names a pass may not move a read past

/// The names a pass may not move a read past: every rebinding of a symbol and
/// every binding declaration that could shadow a free name of an initialiser.
pub(in crate::Stage::TypeScript) struct AnalysisHazards {
	/// Assignment and update targets of every symbol, by name and span.
	pub(in crate::Stage::TypeScript) Writes: Vec<(String, Span)>,

	/// Every declaration of a symbol, by name and span.
	pub(in crate::Stage::TypeScript) Bindings: Vec<(String, Span)>,

	/// Every reference to a symbol, by name and span.
	pub(in crate::Stage::TypeScript) Refs: Vec<(String, Span)>,
}

use Syntactic::TypeScript::Oxc::Span;
