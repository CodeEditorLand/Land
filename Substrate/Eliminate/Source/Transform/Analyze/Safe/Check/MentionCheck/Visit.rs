//! # Eliminate::Transform::Analyze::Safe::Check::MentionCheck::Visit: the mention walk

impl<'ast> Visit<'ast> for CheckMentionCheck<'_> {
	fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
		if let Some(ID) = Node.path.get_ident() {
			match self.Names.iter().any(|Each| *Each == ID.to_string()) {
				true => self.Used = true,

				false => {},
			}
		}

		visit::visit_expr_path(self, Node);
	}

	fn visit_pat_ident(&mut self, Node: &'ast syn::PatIdent) {
		match self.Names.iter().any(|Each| *Each == Node.ident.to_string()) {
			true => self.Used = true,

			false => {},
		}

		visit::visit_pat_ident(self, Node);
	}

	fn visit_macro(&mut self, Node: &'ast syn::Macro) {
		let Text = Node.tokens.to_string();

		match self.Names.iter().any(|Each| Text.contains(Each.as_str())) {
			true => self.Used = true,

			false => {},
		}

		visit::visit_macro(self, Node);
	}
}

use syn::visit::{self, Visit};

use super::CheckMentionCheck;
