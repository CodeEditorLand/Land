//! # Eliminate::Transform::Analyze::Safe::Tests::ClosureIsSafe: A closure has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr("|| { 1 + 1 }"), 100));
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
