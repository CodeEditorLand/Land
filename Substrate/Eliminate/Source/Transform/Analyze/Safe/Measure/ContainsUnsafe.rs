//! # Eliminate::Transform::Analyze::Safe::Measure::ContainsUnsafe: whether the tree contains an unsafe block

/// Whether the tree contains an `unsafe` block.
pub(in crate::Transform::Analyze::Safe) fn Fn(E: &Expr) -> bool {
	let mut Detector = UnsafeDetector::MeasureUnsafeDetector { Found: false };

	Detector.visit_expr(E);

	Detector.Found
}

use syn::{Expr, visit::Visit};

use super::UnsafeDetector;
