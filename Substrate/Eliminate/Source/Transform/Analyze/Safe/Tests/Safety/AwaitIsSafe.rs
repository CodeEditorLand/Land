//! # Eliminate::Transform::Analyze::Safe::Tests::AwaitIsSafe: An `await` expression has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr("service.call().await"), 100));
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
