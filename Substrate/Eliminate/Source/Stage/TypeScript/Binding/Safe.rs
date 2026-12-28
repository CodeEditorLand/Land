//! # Eliminate::Stage::TypeScript::Binding::Safe: the initialiser shapes the port inlines

/// Whether the initialiser is one of the shapes the port inlines.
pub(in crate::Stage::TypeScript) fn Fn(E:&Expression) -> bool {

	matches!(
		E,

		Expression::StringLiteral(_)
			| Expression::NumericLiteral(_)
			| Expression::BooleanLiteral(_)
			| Expression::NullLiteral(_)
			| Expression::BigIntLiteral(_)
			| Expression::RegExpLiteral(_)
			| Expression::TemplateLiteral(_)
			| Expression::ArrayExpression(_)
			| Expression::ObjectExpression(_)
			| Expression::FunctionExpression(_)
			| Expression::ArrowFunctionExpression(_)
			| Expression::CallExpression(_)
			| Expression::NewExpression(_)
			| Expression::Identifier(_)
			| Expression::StaticMemberExpression(_)
			| Expression::ComputedMemberExpression(_)
			| Expression::BinaryExpression(_)
			| Expression::LogicalExpression(_)
			| Expression::ConditionalExpression(_)
			| Expression::AwaitExpression(_)
			| Expression::ParenthesizedExpression(_)
			| Expression::UnaryExpression(_)
			| Expression::ChainExpression(_)
			| Expression::TSAsExpression(_)
			| Expression::TSNonNullExpression(_)
			| Expression::TSSatisfiesExpression(_)
			| Expression::TaggedTemplateExpression(_)
			| Expression::ClassExpression(_)
			| Expression::JSXElement(_)
			| Expression::JSXFragment(_)
			| Expression::SequenceExpression(_)
			| Expression::AssignmentExpression(_)
			| Expression::YieldExpression(_)
	)
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
