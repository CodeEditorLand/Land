//! # Eliminate::Stage::TypeScript::Function::FreeBody: the names a function body reads but does not declare

/// The names a function body reads but does not declare: the names whose
/// resolution must stay the same when the body moves to the call site.
pub(in crate::Stage::TypeScript) fn Fn(Body: &FunctionBody) -> Vec<String> {
	struct Collector {
		/// Names referenced in the body, in visit order.
		Names: Vec<String>,

		/// Names the body itself declares.
		Locals: Vec<String>,
	}

	impl<'a> Visit<'a> for Collector {
		fn visit_identifier_reference(
			&mut self,

			Each: &IdentifierReference<'a>,
		) {
			let Name = Each.name.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}

		fn visit_binding_identifier(&mut self, Each: &BindingIdentifier<'a>) {
			let Name = Each.name.to_string();

			match self.Locals.contains(&Name) {
				true => {},

				false => self.Locals.push(Name),
			}
		}
	}

	let mut Collector = Collector { Names: vec![], Locals: vec![] };

	Collector.visit_function_body(Body);

	Collector
		.Names
		.into_iter()
		.filter(|Name| !Collector.Locals.contains(Name))
		.collect()
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{BindingIdentifier, FunctionBody, IdentifierReference},
	Traverse::Visit,
};
