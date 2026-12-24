//! # Eliminate::Stage::TypeScript::Analysis::Counter::Visit: the node-counting walk

use oxc_ast::AstKind;
use oxc_ast_visit::Visit;

use super::Struct;

impl<'a> Visit<'a> for Struct {
	fn enter_node(&mut self, _Kind:AstKind<'a>) { self.Nodes += 1; }
}
