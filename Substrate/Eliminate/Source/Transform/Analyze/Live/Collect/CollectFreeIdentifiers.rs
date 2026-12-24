//! # Eliminate::Transform::Analyze::Live::Collect::CollectFreeIdentifiers: every bare identifier the expression reads

use syn::{Expr, visit::Visit};

use super::FreeIdentifierCollector;

/// Every bare identifier the expression reads, in visit order.
pub(in crate::Transform::Analyze::Live) fn Fn(E:&Expr) -> Vec<String> {
	let mut Collector = FreeIdentifierCollector::Struct { Identifiers:vec![] };

	Collector.visit_expr(E);

	Collector.Identifiers
}
