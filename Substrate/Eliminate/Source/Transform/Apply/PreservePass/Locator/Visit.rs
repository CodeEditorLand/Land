//! # Eliminate::Transform::Apply::PreservePass::Locator::Visit: walk a file for the read

impl<'a, 'ast> Visit<'ast> for PreservePassLocator<'a> {

	fn visit_block(&mut self, Block:&'ast syn::Block) {
		for Stmt in &Block.stmts {
			match self.Found {
				Some(_) => return,

				None => {},
			}

			if let Some(Found) = Find::Fn::Fn(Stmt, self.Name, self.Init) {
				self.Found = Some(Found);
			}
		}

		visit::visit_block(self, Block);
	}
}

use syn::visit::{self, Visit};

use crate::Transform::Locate::Find;

use super::PreservePassLocator;
