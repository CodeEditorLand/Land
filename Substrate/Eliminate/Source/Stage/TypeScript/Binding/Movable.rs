//! # Eliminate::Stage::TypeScript::Binding::Movable: whether the initialiser may move past a statement

/// Whether the initialiser may move past an intervening statement: a literal,
/// a bare name or a parenthesised one; a member read copies the property and
/// leaves the base mutable, so it stays adjacent.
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

		Expression::ParenthesizedExpression(Inner) => Fn(&Inner.expression),

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
