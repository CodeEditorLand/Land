//! # Eliminate::Stage::TypeScript::Analysis::FreeNames: the identifier names an expression reads

/// The identifier names an expression reads.
pub(in crate::Stage::TypeScript) fn Fn(E: &Expression) -> Vec<String> {
	struct Collector {
		/// Names seen so far, in visit order.
		Names: Vec<String>,
	}

	impl<'a> Visit<'a> for Collector {
		fn visit_identifier_reference(&mut self, It: &IdentifierReference<'a>) {
			let Name = It.name.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}
	}

	let mut Collector = Collector { Names: vec![] };

	Collector.visit_expression(E);

	Collector.Names
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{Expression, IdentifierReference},
	Traverse::Visit,
};
