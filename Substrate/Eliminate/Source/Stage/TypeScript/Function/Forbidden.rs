//! # Eliminate::Stage::TypeScript::Function::Forbidden: whether the body reads `this`, `super`, `arguments` or `new.target`

/// Whether the body reads `this`, `super`, `arguments` or `new.target`,
/// which an arrow function does not bind of its own.
pub(in crate::Stage::TypeScript) fn Fn(Body: &FunctionBody) -> bool {
	struct Finder {
		/// True once a forbidden read is seen.
		Found: bool,
	}

	impl<'a> Visit<'a> for Finder {
		fn visit_this_expression(&mut self, _Each: &ThisExpression) {
			self.Found = true;
		}

		fn visit_super(&mut self, _Each: &Super) { self.Found = true; }

		fn visit_new_target(&mut self, _Each: &NewTarget) {
			self.Found = true;
		}

		fn visit_identifier_reference(
			&mut self,

			Each: &IdentifierReference<'a>,
		) {
			match Each.name == "arguments" {
				true => self.Found = true,

				false => {},
			}
		}
	}

	let mut Finder = Finder { Found: false };

	Finder.visit_function_body(Body);

	Finder.Found
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		FunctionBody, IdentifierReference, NewTarget, Super, ThisExpression,
	},
	Traverse::Visit,
};