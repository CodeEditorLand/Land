//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarUnsafeWhenMovedIntoStructField: A struct field shorthand moves the value it names.

#[test]
fn Fn() {

	// A struct field shorthand moves the value it names.
	let Between = ParseStmts("fn f() { let _r = Foo { path }; }");

	assert!(!crate::Transform::Analyze::Live::Fn::Fn(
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
