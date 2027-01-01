//! # Eliminate::Transform::Analyze::Live::Collect::FreeIdentifierCollector::Visit: the free-identifier walk

impl<'ast> Visit<'ast> for CollectFreeIdentifierCollector {
	fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let Name = Identifier.to_string();

						match self.Identifiers.contains(&Name) {
							true => {},

							false => self.Identifiers.push(Name),
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}

	// A call's callee path names a function or constructor, not a value.
	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		match &*Node.func {
			Expr::Path(_) => {},

			Other => self.visit_expr(Other),
		}

		for Argument in &Node.args {
			self.visit_expr(Argument);
		}
	}

	// A macro's body is a token stream: its identifiers and format captures
	// are free variables too, even though the AST visitor stops at the macro.
	fn visit_expr_macro(&mut self, Node: &'ast syn::ExprMacro) {
		CollectTokenNames::Fn(&Node.mac.tokens, &mut self.Identifiers);
	}

	fn visit_stmt_macro(&mut self, Node: &'ast syn::StmtMacro) {
		CollectTokenNames::Fn(&Node.mac.tokens, &mut self.Identifiers);
	}
}

use syn::{Expr, visit::Visit};

use super::{super::CollectTokenNames, CollectFreeIdentifierCollector};
