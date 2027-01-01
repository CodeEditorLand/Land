//! # Eliminate::Transform::Analyze::Safe::Tests::StructLiteralIsSafe: A struct literal has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr("Opts { a: 1, b: 2 }"), 100));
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
