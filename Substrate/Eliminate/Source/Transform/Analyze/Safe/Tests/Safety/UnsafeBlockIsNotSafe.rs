//! # Eliminate::Transform::Analyze::Safe::Tests::UnsafeBlockIsNotSafe: An `unsafe` block makes the initialiser unsafe.

#[test]
fn Fn() {

	assert!(!Fn::Fn(&ParseExpr("unsafe { *ptr }"), 100));
}

use syn::{Expr, Stmt};

use crate::Transform::Analyze::Safe::{
	Fn,
	Support::Measure::NodeCount,
	Tests::Support::{
		ParseExpr::Fn as ParseExpr,
		ParseStmts::Fn as ParseStmts,
	},
};
