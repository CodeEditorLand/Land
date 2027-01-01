//! # Eliminate::Transform::Apply::PreservePass::Struct::Visit: walk blocks innermost first

impl<'a, 'ast> Visit<'ast> for ApplyPreservePass<'a> {

	fn visit_block(&mut self, Block:&'ast syn::Block) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		// Bottom-up: an inner binding is inlined before the outer binding
		// whose initialiser contains it, so a read inside the inner block
		// is rewritten while the block is still parsed as Rust.
		visit::visit_block(self, Block);

		match self.Found {
			Some(_) => return,

			None => {},
		}

		let Candidates = Eligible::Fn::Fn(Block, self.Options);

		for Each in &Candidates {
			match self.Try(Block, Each) {
				Some(Next) => {
					self.Found = Some(Next);

					return;
				},

				None => {},
			}
		}
	}
}

use syn::visit::{self, Visit};

use crate::Transform::Decide::Eligible;

use super::ApplyPreservePass;
