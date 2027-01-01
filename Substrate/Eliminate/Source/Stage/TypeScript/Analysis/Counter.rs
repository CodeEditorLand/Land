//! # Eliminate::Stage::TypeScript::Analysis::Counter: the node counter behind the size ceiling

/// The node counter behind the size ceiling.
pub(in crate::Stage::TypeScript) struct AnalysisCounter {

	pub(in crate::Stage::TypeScript) Nodes:usize,
}

#[path = "Counter/Visit.rs"]
mod Visit;
