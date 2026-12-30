//! # Eliminate::Transform::Analyze::Safe::Tests::NodeCountLiteral: A literal is one expression node.

#[test]
fn Fn() {

	assert_eq!(NodeCount::Fn(&ParseExpr("1")), 1);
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
