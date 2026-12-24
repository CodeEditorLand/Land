//! # Eliminate::Transform::Analyze::Safe::Tests::NodeCountCall: A call with a path callee and two path arguments is four nodes.

#[test]
fn Fn() {
	assert_eq!(NodeCount::Fn(&ParseExpr("f(A, B)")), 4);
}

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;
