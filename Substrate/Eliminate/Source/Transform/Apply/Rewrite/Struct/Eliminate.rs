//! # Eliminate::Transform::Apply::Rewrite::Struct::Eliminate: remove one block's bindings

impl<'a> ApplyRewrite<'a> {

	/// Remove bindings from one block until none is eligible.
	pub(super) fn Eliminate(&mut self, Block:&mut syn::Block) {
		loop {
			let Candidates = Eligible::Fn::Fn(Block, self.Options);

			let mut Removed = false;

			for Each in &Candidates {
				let Done = {
					Substitute::Fn(
						&mut Block.stmts[Each.Candidate.StmtIndex + 1..],

						&Each.Candidate.Identifier,

						&Each.Candidate.Initializer,

						Each.Candidate.Type.as_ref(),
					)
				};

				match Done {
					true => {
						Block.stmts.remove(Each.Candidate.StmtIndex);

						self.Changed = true;

						Removed = true;

						break;
					},

					false => {},
				}
			}

			match Removed {
				true => {},

				false => break,
			}
		}
	}
}

use crate::Transform::Decide::Eligible;

use super::{super::Substitute, ApplyRewrite};
