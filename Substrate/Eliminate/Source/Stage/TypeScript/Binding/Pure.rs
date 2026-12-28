//! # Eliminate::Stage::TypeScript::Binding::Pure: a literal, a name or a member read of one

/// Whether the initialiser is a literal, a name or a member read of one: it
/// can move past other statements without reordering an effect.
pub(in crate::Stage::TypeScript) fn Fn(E:&Expression) -> bool {

	match E {
		Expression::StringLiteral(_)

		| Expression::NumericLiteral(_)

		| Expression::BooleanLiteral(_)

		| Expression::NullLiteral(_)

		| Expression::BigIntLiteral(_)

		| Expression::RegExpLiteral(_)

		| Expression::Identifier(_) => true,

		Expression::TemplateLiteral(Template) => {
			Template.expressions.is_empty()
		},

		Expression::StaticMemberExpression(Member) => Fn(&Member.object),

		Expression::ParenthesizedExpression(Inner) => Fn(&Inner.expression),

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
