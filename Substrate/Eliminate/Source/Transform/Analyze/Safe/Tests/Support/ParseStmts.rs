//! # Eliminate::Transform::Analyze::Safe::Tests::Support::ParseStmts: Parse `Source` and return the statements of its first function body.

pub fn Fn(Source: &str) -> Vec<Stmt> {
	let File: syn::File = syn::parse_str(Source).expect("parse");

	match &File.items[0] {
		syn::Item::Fn(Found) => Found.block.stmts.clone(),

		_ => vec![],
	}
}

use syn::{Expr, Stmt};

use crate::Transform::Analyze::Safe::{
	Fn,
	Support::Measure::NodeCount,
	Tests::Support::ParseExpr::Fn as ParseExpr,
};
