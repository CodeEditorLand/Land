//! # Eliminate::Transform::Apply::Rewrite::Struct::VisitMut: walk blocks bottom-up

impl<'a> VisitMut for ApplyRewrite<'a> {

	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		// Bottom-up: the inner blocks are processed before this one.
		visit_mut::visit_block_mut(self, Block);

		self.Eliminate(Block);
	}
}

use syn::visit_mut::{self, VisitMut};

use super::ApplyRewrite;
