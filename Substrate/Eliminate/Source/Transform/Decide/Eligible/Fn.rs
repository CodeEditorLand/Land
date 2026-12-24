//! # Eliminate::Transform::Decide::Eligible::Fn: every eligible binding in a block

use crate::Contract::Options;
use crate::Transform::Analyze::{Count, Live, Safe, Splice};
use crate::Transform::Decide::Collect;
use crate::Transform::Locate::{Find, Site};

use super::Struct;

/// Every eligible binding in `Block`, in statement order.
pub fn Fn(Block:&syn::Block, Options:&Options::Struct) -> Vec<Struct> {
	let Candidates = Collect::Fn(Block, Options.InlineComments);

	let mut Found = Vec::new();

	for Candidate in Candidates {
		match Safe::Fn::Fn(&Candidate.Initializer, Options.MaxSize) {
			true => {},

			false => continue,
		}

		// A pure initialiser (a name, literal or field of one) may move past
		// other statements; anything else may only move into the statement
		// that immediately follows the binding, and `Splice` still refuses it
		// where the read is not evaluated first, borrows into the statement's
		// value, or collides with a free variable.
		let Pure = Safe::Pure::Fn(&Candidate.Initializer);

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let (RefCount, InClosure, InLoop, InMove) =
			Count::Fn(&Candidate.Identifier, StmtsAfter);

		let Unused = Safe::Crossable::Fn(&Candidate.Initializer)
			&& Safe::Unused::Fn(&Candidate.Initializer, StmtsAfter);

		match RefCount != 1
			|| (InClosure
				&& !matches!(
					&Candidate.Initializer,
					syn::Expr::Lit(_) | syn::Expr::Path(_)
				)
				&& !(Unused && !InMove))
			|| (InLoop
				&& !matches!(&Candidate.Initializer, syn::Expr::Lit(_))
				&& !Unused)
		{
			true => continue,

			false => {},
		}

		let Site = Site::Fn(StmtsAfter, &Candidate.Identifier);

		// An impure initialiser may cross intervening statements only when they
		// contain no effectful expression; a non-movable pure read (a field
		// whose base could move) or a chain of pure method calls on one may
		// cross when the intervening statements neither write nor shadow its
		// free names. `Live::Fn::Fn` still checks that a free name was not moved.
		let Reordered = match Safe::Movable::Fn(&Candidate.Initializer) {
			true => false,

			false => {
				match Site {
					0 => false,

					_ => {
						!(Splice::Effectless::Fn(&StmtsAfter[..Site])
							|| (Safe::Crossable::Fn(&Candidate.Initializer)
								&& Safe::Quiet::Fn(
									&Candidate.Initializer,
									&StmtsAfter[..Site],
								)))
					},
				}
			},
		};

		match Reordered {
			true => continue,

			false => {},
		}

		match Live::Fn::Fn(&Candidate.Initializer, &StmtsAfter[..Site]) {
			true => {},

			false => continue,
		}

		let UseStmt = match StmtsAfter.get(Site) {
			Some(UseStmt) => UseStmt,

			None => continue,
		};

		match Live::AtUse::Fn(&Candidate.Initializer, UseStmt) {
			true => {},

			false => continue,
		}

		let Some(Located) =
			Find::Fn::Fn(UseStmt, &Candidate.Identifier, &Candidate.Initializer)
		else {
			continue;
		};

		match Splice::Fn(
			&Candidate.Initializer,
			UseStmt,
			&Located,
			Candidate.Type.is_some(),
		) {
			true => {},

			false => continue,
		}

		Found.push(Struct { Candidate, Site });
	}

	Found
}
