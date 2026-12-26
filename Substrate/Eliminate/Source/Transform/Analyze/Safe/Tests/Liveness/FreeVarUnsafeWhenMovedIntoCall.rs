//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarUnsafeWhenMovedIntoCall: A call that takes the variable by value moves it.

#[test]
fn Fn() {

	// A function that takes `x` by value consumes it.
	let Between = ParseStmts("fn f() { g(var); }");

	assert!(!crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("var.clone()"),

		&Between
	));
}

use syn::{Expr, Stmt};

use crate::Transform::Analyze::Safe::{
	Fn,
	Support::Measure::NodeCount,
	Tests::Support::{
		ParseExpr::Fn as ParseExpr,
		ParseStmts::Fn as ParseStmts,
	},
};
