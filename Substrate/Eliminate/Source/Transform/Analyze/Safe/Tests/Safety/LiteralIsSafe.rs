//! # Eliminate::Transform::Analyze::Safe::Tests::LiteralIsSafe: A literal is within any ceiling and has no `unsafe`.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	assert!(Fn::Fn(&ParseExpr("42"), 100));
}
