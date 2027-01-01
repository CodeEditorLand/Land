//! # Eliminate::Stage::TypeScript::Binding::Stable: whether the initialiser yields the same value again

/// Whether the initialiser yields the same value when evaluated again inside
/// a loop or closure: a literal, or a bare name whose only binding is its own
/// declaration and which is never rebound after the declaration.
pub(in crate::Stage::TypeScript) fn Fn(
	E:&Expression,

	Free:&[String],

	Hazards:&Hazards::AnalysisHazards,

	DeclEnd:u32,
) -> bool {

	match E {
		Expression::StringLiteral(_)

		| Expression::NumericLiteral(_)

		| Expression::BooleanLiteral(_)

		| Expression::NullLiteral(_)

		| Expression::BigIntLiteral(_)

		| Expression::RegExpLiteral(_) => true,

		Expression::TemplateLiteral(Template) => {
			Template.expressions.is_empty()
		},

		Expression::Identifier(_) => {
			Free.iter().all(|Name| {
				Hazards.Bindings.iter().filter(|(Each, _)| Each == Name).count()

					== 1
					&& !Hazards.Writes.iter().any(|(Each, Span)| {
						Each == Name && Span.start > DeclEnd
					})
			})
		},

		Expression::ParenthesizedExpression(Inner) => {
			Fn(&Inner.expression, Free, Hazards, DeclEnd)
		},

		// A pure read whose base is never used after the declaration cannot
		// change either: moving the read into the loop or closure is safe.
		_ => {
			super::Pure::Fn(E)

				&& Free.iter().all(|Name| {
					Hazards
						.Bindings
						.iter()
						.filter(|(Each, _)| Each == Name)
						.count()

						== 1
						&& !Hazards.Refs.iter().any(|(Each, Span)| {
							Each == Name && Span.start > DeclEnd
						})
				})
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;

use crate::Stage::TypeScript::Support::Analysis::Hazards;
