//! # Eliminate::Transform::Analyze::Safe::Tests::QuestionMarkIsSafe: A `?` expression has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr("foo().map_err(|e| e)?"), 100));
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
