//! # Eliminate::Stage::TypeScript::Analysis::Counter::Visit: the node-counting walk

impl<'a> Visit<'a> for AnalysisCounter {
	fn enter_node(&mut self, _Kind: AstKind<'a>) { self.Nodes += 1; }
}

use Syntactic::TypeScript::{Oxc::Ast::AstKind, Traverse::Visit};

use super::AnalysisCounter;
