//! # Eliminate::Transform::Analyze::Safe::Tests::ClosureIsSafe: A closure has no `unsafe` and fits the ceiling.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	assert!(Fn::Fn(&ParseExpr("|| { 1 + 1 }"), 100));
}
