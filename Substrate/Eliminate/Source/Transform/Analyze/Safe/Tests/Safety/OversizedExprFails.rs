//! # Eliminate::Transform::Analyze::Safe::Tests::OversizedExprFails: An expression over the node ceiling is refused.

#[test]
fn Fn() {
	assert!(!Fn::Fn(&ParseExpr("a + b + c + d + e + f + g + h"), 5));
}

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;
