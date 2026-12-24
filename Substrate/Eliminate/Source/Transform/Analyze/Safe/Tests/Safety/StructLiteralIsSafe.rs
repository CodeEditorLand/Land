//! # Eliminate::Transform::Analyze::Safe::Tests::StructLiteralIsSafe: A struct literal has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {
	assert!(Fn::Fn(&ParseExpr("Opts { a: 1, b: 2 }"), 100));
}

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;
