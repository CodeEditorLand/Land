//! # Eliminate::Transform::Analyze::Safe::Tests::NodeCountBinary: A binary expression with two paths is three nodes.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	assert_eq!(NodeCount::Fn(&ParseExpr("A + B")), 3);
}
