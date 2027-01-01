//! # Eliminate::Transform::Analyze::Safe::Tests::MacroCallIsSafe: A macro call has no `unsafe` and fits the ceiling.

#[test]
fn Fn() {

	assert!(Fn::Fn(&ParseExpr(r#"json!({ "key": val })"#), 100));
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
