//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarSafeWhenDifferentVarMoved: Moving a different variable leaves the checked one live.

#[test]
fn Fn() {
	// A different variable moves; the one under test is untouched.
	let Between = ParseStmts("fn f() { let _r = Foo { other }; }");

	assert!(crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("path.clone()"),
		&Between
	));
}

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;
