//! # Eliminate::Transform::Analyze::Safe::Measure::NodeCount: how many expression nodes the tree contains

/// How many expression nodes the tree contains.
pub(in crate::Transform::Analyze::Safe) fn Fn(E: &Expr) -> usize {
	let mut Counter = NodeCounter::MeasureNodeCounter { Count: 0 };

	Counter.visit_expr(E);

	Counter.Count
}

use syn::{Expr, visit::Visit};

use super::NodeCounter;
