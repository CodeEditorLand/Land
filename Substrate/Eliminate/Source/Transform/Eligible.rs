//! # Eliminate::Transform::Eligible: the bindings a block may inline
//!
//! ## Contract
//!
//! - `Struct`: one eligible binding (`Candidate`) and the `Site` index of the
//!   statement that reads it, relative to the statements after the binding.
//! - `Fn(Block:&Block, Options:&Options::Struct) -> Vec<Struct>`: every
//!   eligible binding in `Block`, in statement order.
//! - `MUST` accept a binding only when `Safe::Fn` passes, `Count::Fn` reports
//!   exactly one read, a loop read has a literal initialiser (or a crossable
//!   one whose free names are unused after the declaration), a closure read has
//!   a literal or bare-path initialiser (or the same unused crossable one), a
//!   non-movable initialiser (`Safe::Movable`) sits in the statement
//!   immediately after the binding, `Live::Fn` and `Live::AtUse` pass, and
//!   `Find::Fn` plus `Splice::Fn` accept the read (mechanism: `continue`
//!   guards).
//! - `MUST` keep an impure initialiser out of a macro token stream unless the
//!   macro is an expression macro, out of a borrow that escapes the statement,
//!   and out of any position that is not evaluated before earlier effects;
//!   `Splice` owns those refusals.
//!
//! ## Limits
//!
//! - Does not rewrite anything; `Rewrite` and `PreservePass` apply the
//!   decision.
//! - Does not check whether the read sits in a borrowing position; that is
//!   `Splice`'s question over `Find`'s answer.
//! - Does not search for a second read; any count other than one refuses the
//!   binding.
//!
//! Because: the AST rewriter and the byte-preserving splice must inline the
//! same set, so the decision is stated once.

use crate::Options;
use super::{Candidate, Collect, Count, Find, Live, Safe, Site, Splice};

/// One binding that passed every predicate and the statement that reads it.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The binding: its name, statement index and cloned initialiser.
	pub Candidate:Candidate::Struct,

	/// The index of the reading statement, relative to the statements after
	/// the binding.
	pub Site:usize,
}

/// Every eligible binding in `Block`, in statement order.
pub fn Fn(Block:&syn::Block, Options:&Options::Struct) -> Vec<Struct> {
	let Candidates = Collect::Fn(Block, Options.InlineComments);

	let mut Found = Vec::new();

	for Candidate in Candidates {
		match Safe::Fn(&Candidate.Initializer, Options.MaxSize) {
			true => {},

			false => continue,
		}

		// A pure initialiser (a name, literal or field of one) may move past
		// other statements; anything else may only move into the statement
		// that immediately follows the binding, and `Splice` still refuses it
		// where the read is not evaluated first, borrows into the statement's
		// value, or collides with a free variable.
		let Pure = Safe::Pure(&Candidate.Initializer);

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let (RefCount, InClosure, InLoop, InMove) =
			Count::Fn(&Candidate.Identifier, StmtsAfter);

		let Crossable = Safe::Crossable(&Candidate.Initializer);

		let Unused =
			Crossable && Safe::Unused(&Candidate.Initializer, StmtsAfter);

		let LoopUnsafe = InLoop
			&& !matches!(&Candidate.Initializer, syn::Expr::Lit(_))
			&& !Unused;

		let ClosureUnsafe = InClosure
			&& !matches!(
				&Candidate.Initializer,
				syn::Expr::Lit(_) | syn::Expr::Path(_)
			)
			&& !(Unused && !InMove);

		match RefCount != 1 || ClosureUnsafe || LoopUnsafe {
			true => continue,

			false => {},
		}

		let Site = Site::Fn(StmtsAfter, &Candidate.Identifier);

		// An impure initialiser may cross intervening statements only when they
		// contain no effectful expression; a non-movable pure read (a field
		// whose base could move) or a chain of pure method calls on one may
		// cross when the intervening statements neither write nor shadow its
		// free names. `Live::Fn` still checks that a free name was not moved.
		let Reordered = match Safe::Movable(&Candidate.Initializer) {
			true => false,

			false => {
				match Site {
					0 => false,

					_ => {
						!(Splice::Effectless(&StmtsAfter[..Site])
							|| (Safe::Crossable(&Candidate.Initializer)
								&& Safe::Quiet(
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

		match Live::Fn(&Candidate.Initializer, &StmtsAfter[..Site]) {
			true => {},

			false => continue,
		}

		let UseStmt = match StmtsAfter.get(Site) {
			Some(UseStmt) => UseStmt,

			None => continue,
		};

		match Live::AtUse(&Candidate.Initializer, UseStmt) {
			true => {},

			false => continue,
		}

		let Some(Located) =
			Find::Fn(UseStmt, &Candidate.Identifier, &Candidate.Initializer)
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
