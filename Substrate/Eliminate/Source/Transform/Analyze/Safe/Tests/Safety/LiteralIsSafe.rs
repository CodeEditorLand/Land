//! # Eliminate::Transform::Analyze::Safe::Tests::LiteralIsSafe: A literal is within any ceiling and has no `unsafe`.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr("42"), 100));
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
