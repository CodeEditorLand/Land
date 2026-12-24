//! # Eliminate::Transform::Apply::Rewrite::Struct::VisitMut: walk blocks bottom-up

use syn::visit_mut::{self, VisitMut};

use super::Struct;

impl<'a> VisitMut for Struct<'a> {
	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		// Bottom-up: the inner blocks are processed before this one.
		visit_mut::visit_block_mut(self, Block);

		self.Eliminate(Block);
	}
}
