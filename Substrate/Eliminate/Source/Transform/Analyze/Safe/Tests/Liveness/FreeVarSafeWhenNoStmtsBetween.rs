//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarSafeWhenNoStmtsBetween: A free variable is live when no statement sits between.

#[test]
fn Fn() {

	// `var.clone()` with nothing between declaration and use is safe.
	assert!(crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("var.clone()"),

		&[]
	));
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
