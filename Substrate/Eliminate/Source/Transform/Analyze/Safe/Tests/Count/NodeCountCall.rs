//! # Eliminate::Transform::Analyze::Safe::Tests::NodeCountCall: A call with a path callee and two path arguments is four nodes.

#[test]
fn Fn() {

	assert_eq!(NodeCount::Fn(&ParseExpr("f(A, B)")), 4);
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
