//! # Eliminate::Transform::Analyze::Safe::Measure::EffectDetector::Visit: the effect walk

impl<'ast> Visit<'ast> for MeasureEffectDetector {

	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Pure {
			false => return,

			true => {},
		}

		match Node {
			Expr::Lit(_) | Expr::Path(_) => {},

			Expr::Field(Field) => self.visit_expr(&Field.base),

			Expr::Paren(Paren) => self.visit_expr(&Paren.expr),

			Expr::Reference(Reference) => self.visit_expr(&Reference.expr),

			_ => self.Pure = false,
		}
	}
}

use syn::{Expr, visit::Visit};

use super::MeasureEffectDetector;
