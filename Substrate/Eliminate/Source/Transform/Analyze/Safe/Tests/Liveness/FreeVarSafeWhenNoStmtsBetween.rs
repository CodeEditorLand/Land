//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarSafeWhenNoStmtsBetween: A free variable is live when no statement sits between.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	// `var.clone()` with nothing between declaration and use is safe.
	assert!(crate::Transform::Analyze::Live::Fn::Fn(&ParseExpr("var.clone()"), &[]));
}
