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

use crate::Transform::Analyze::Safe::{
	Fn,
	Support::Measure::NodeCount,
	Tests::Support::{
		ParseExpr::Fn as ParseExpr,
		ParseStmts::Fn as ParseStmts,
	},
};
