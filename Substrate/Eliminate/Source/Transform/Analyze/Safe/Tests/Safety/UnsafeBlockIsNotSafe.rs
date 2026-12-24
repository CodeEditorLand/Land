//! # Eliminate::Transform::Analyze::Safe::Tests::UnsafeBlockIsNotSafe: An `unsafe` block makes the initialiser unsafe.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	assert!(!Fn::Fn(&ParseExpr("unsafe { *ptr }"), 100));
}
