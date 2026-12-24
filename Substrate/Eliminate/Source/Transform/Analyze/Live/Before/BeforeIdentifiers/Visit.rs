//! # Eliminate::Transform::Analyze::Live::Before::BeforeIdentifiers::Visit: the pre-read identifier walk

impl<'ast> Visit<'ast> for Struct {
	// Arithmetic operands read or borrow; they do not move or collide.
	fn visit_expr_binary(&mut self, _Node:&'ast syn::ExprBinary) {}

	fn visit_expr_unary(&mut self, _Node:&'ast syn::ExprUnary) {}

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let End = Node.span().end();

						match (End.line, End.column) <= self.Read {
							true => {
								PushName::Fn(
									&Identifier.to_string(),
									&mut self.Names,
								)
							},

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		syn::visit::visit_expr_path(self, Node);
	}

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		CollectBefore::Fn(&Node.mac.tokens, self.Read, &mut self.Names);
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		CollectBefore::Fn(&Node.mac.tokens, self.Read, &mut self.Names);
	}
}

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::Transform::Analyze::Live::Collect::PushName;

use super::super::CollectBefore;
use super::Struct;
