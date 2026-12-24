//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarSafeWhenVarOnlyBorrowed: A borrow between declaration and use does not move the variable.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	// `&var` between the two is a borrow, not a move.
	let Between = ParseStmts("fn f() { let _r = &var; }");

	assert!(crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("var.clone()"),
		&Between
	));
}
