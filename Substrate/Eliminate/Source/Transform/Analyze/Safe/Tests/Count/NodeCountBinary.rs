//! # Eliminate::Transform::Analyze::Safe::Tests::NodeCountBinary: A binary expression with two paths is three nodes.

#[test]
fn Fn() {

	assert_eq!(NodeCount::Fn(&ParseExpr("A + B")), 3);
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
