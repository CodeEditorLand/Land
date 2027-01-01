//! # Eliminate::Transform::Analyze::Safe::Check::FreeNames::Visit: the free-name walk

impl<'ast> Visit<'ast> for CheckFreeNames<'_> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		if let Some(ID) = Node.path.get_ident() {
			let Name = ID.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}

		visit::visit_expr_path(self, Node);
	}
}

use syn::visit::{self, Visit};

use super::CheckFreeNames;
