//! # Eliminate::Transform::Analyze::Safe::Tests::Support::ParseExpr: Parse one expression from `Source`.

pub fn Fn(Source: &str) -> Expr {
	syn::parse_str(Source).expect("parse expression")
}

use syn::{Expr, Stmt};

use crate::Transform::Analyze::Safe::{
	Fn,
	Support::Measure::NodeCount,
	Tests::Support::ParseStmts::Fn as ParseStmts,
};
