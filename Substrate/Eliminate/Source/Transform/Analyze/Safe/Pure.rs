//! # Eliminate::Transform::Analyze::Safe::Pure: a plain name, literal or field of one

/// Whether an expression is a plain name or literal: a variable, const,
/// definition, function item, literal, a field of one, a parenthesised one or
/// a reference to one.
///
/// Anything that calls, indexes, constructs a temporary, branches or opens a
/// block is refused: inlining it can shorten a temporary's lifetime or
/// reorder its effects.
pub fn Fn(E: &Expr) -> bool {
	let mut Detector = EffectDetector::MeasureEffectDetector { Pure: true };

	Detector.visit_expr(E);

	Detector.Pure
}

use syn::{Expr, visit::Visit};

use super::Support::Measure::EffectDetector;
