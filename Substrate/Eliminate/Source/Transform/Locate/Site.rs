//! # Eliminate::Transform::Locate::Site: where the one read happens
//!
//! ## Contract
//!
//! - `Fn(Stmts:&[Stmt], Target:&str) -> usize`: the index of the first
//!   statement in `Stmts` that reads `Target`, or `Stmts.len()` when none does.
//! - `MUST` measure each statement through `Count::Fn` rather than a second
//!   scan (mechanism: `Count::Fn` per statement).
//!
//! ## Limits
//!
//! - Returns a slice length when the name is not read, so a caller that indexes
//!   with it must handle the out-of-range value.
//! - Does not report whether the read is inside a loop or closure.

/// The index of the first statement that reads `Target`.
pub fn Fn(Stmts: &[Stmt], Target: &str) -> usize {
	for (Index, Statement) in Stmts.iter().enumerate() {
		let (Refs, ..) = Count::Fn(Target, std::slice::from_ref(Statement));

		match Refs > 0 {
			true => return Index,

			false => {},
		}
	}

	Stmts.len()
}

use syn::Stmt;

use crate::Transform::Analyze::Count;
