//! # Eliminate::Stage::TypeScript::Analysis::Scan::Visit: the program scan walk

impl<'a> Visit<'a> for AnalysisScan {

	fn enter_node(&mut self, Kind:AstKind<'a>) {
		match Kind {
			AstKind::CallExpression(_)

			| AstKind::NewExpression(_)

			| AstKind::TaggedTemplateExpression(_)

			| AstKind::AssignmentExpression(_)

			| AstKind::UpdateExpression(_)

			| AstKind::AwaitExpression(_)

			| AstKind::YieldExpression(_)

			| AstKind::ImportExpression(_) => self.Effects.push(Kind.span()),

			AstKind::UnaryExpression(Unary)

				if matches!(Unary.operator, UnaryOperator::Delete) =>
			{
				self.Effects.push(Kind.span());
			},

			AstKind::IdentifierReference(ID) => {
				self.Names.push((ID.name.to_string(), ID.span));
			},

			_ => {},
		}
	}
}

use Syntactic::TypeScript::{
	Oxc::{
		Ast::{AstKind, ast::UnaryOperator},
		GetSpan,
	},
	Traverse::Visit,
};

use super::AnalysisScan;
