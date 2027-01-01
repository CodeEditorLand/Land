//! # Eliminate::Transform::Analyze::Live::Move::IsMovedInStmts: whether the target is consumed by value

/// Whether `Target` is consumed by value in any of the statements.
///
/// A bare path in a call argument, a struct field, an array element, a tuple
/// element, a return value or a `let` right-hand side transfers ownership.
pub(in crate::Transform::Analyze::Live) fn Fn(
	Target: &str,

	Stmts: &[Stmt],

	SkipOperators: bool,
) -> bool {
	for Statement in Stmts {
		let mut Detector = MoveDetector::MoveMoveDetector {
			Found: false,

			SkipOperators,

			Target,
		};

		Detector.visit_stmt(Statement);

		match Detector.Found {
			true => return true,

			false => {},
		}
	}

	false
}

use syn::{Stmt, visit::Visit};

use super::MoveDetector;
