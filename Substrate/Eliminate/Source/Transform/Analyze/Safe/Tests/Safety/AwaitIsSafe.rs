//! # Eliminate::Transform::Analyze::Safe::Tests::AwaitIsSafe: An `await` expression has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {
	assert!(Fn::Fn(&ParseExpr("service.call().await"), 100));
}

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;
