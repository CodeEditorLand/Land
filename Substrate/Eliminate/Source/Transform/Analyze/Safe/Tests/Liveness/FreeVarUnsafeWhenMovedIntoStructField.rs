//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarUnsafeWhenMovedIntoStructField: A struct field shorthand moves the value it names.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	// A struct field shorthand moves the value it names.
	let Between = ParseStmts("fn f() { let _r = Foo { path }; }");

	assert!(!crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("path.clone()"),
		&Between
	));
}
