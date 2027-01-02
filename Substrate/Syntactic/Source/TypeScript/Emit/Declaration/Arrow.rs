//! # Syntactic::TypeScript::Emit::Declaration::Arrow: OXC-backed arrow const declaration

/// Print one `const <Name> = (params): Return => Body;` declaration (optional `export`).

/// Parameters, return annotation, arrow expression and const wrapper are OXC AST
/// nodes printed through `Emit::Node::Fn`; no declaration text is hand-built.
pub fn Fn<'a>(
	Name: &str,

	Export: bool,

	Params: &[(&str, &str)],

	Return_Type: &str,

	Body: Expression<'a>,

	Allocator: &'a Allocator,
) -> String {
	let Builder = AstBuilder::new(Allocator);

	let Return = Parse_Type(Allocator, Return_Type)
		.unwrap_or_else(|_| panic!("arrow return type `{Return_Type}` parses"));

	let mut Items: oxc_allocator::Vec<'a, FormalParameter<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for (Param_Name, Param_Type) in Params {
		let Type = Parse_Type(Allocator, Param_Type)
			.unwrap_or_else(|_| panic!("arrow param type `{Param_Type}` parses"));

		Items.push(FormalParameter::new(
			SPAN,
			oxc_allocator::Vec::new_in(&Builder),
			BindingPattern::new_binding_identifier(
				SPAN,
				Allocator.alloc_str(Param_Name),
				&Builder,
			),
			Some(TSTypeAnnotation::boxed(SPAN, Type, &Builder)),
			None,
			false,
			None,
			false,
			false,
			&Builder,
		));
	}

	let Parameters = FormalParameters::boxed(
		SPAN,
		FormalParameterKind::FormalParameter,
		Items,
		None,
		&Builder,
	);

	let Arrow = Expression::new_arrow_function_expression(
		SPAN,
		false,
		None,
		Parameters,
		Some(TSTypeAnnotation::boxed(SPAN, Return, &Builder)),
		ArrowFunctionBody::from(Body),
		&Builder,
	);

	let Declarator = VariableDeclarator::new(
		SPAN,
		BindingPattern::new_binding_identifier(
			SPAN,
			Allocator.alloc_str(Name),
			&Builder,
		),
		None,
		Some(Arrow),
		false,
		&Builder,
	);

	let mut Decls: oxc_allocator::Vec<'a, VariableDeclarator<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	Decls.push(Declarator);

	let Decl = OxcDeclaration::VariableDeclaration(
		VariableDeclaration::boxed(
			SPAN,
			VariableDeclarationKind::Const,
			Decls,
			false,
			&Builder,
		),
	);

	let Statement = match Export {
		true => Statement::new_export_declaration(SPAN, Decl, &Builder),

		false => Statement::from(Decl),
	};

	crate::TypeScript::Emit::Node::Fn(
		&Statement,
		oxc_codegen::Context::default().with_typescript(),
	)
}

use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		ArrowFunctionBody,
		BindingPattern,
		Declaration as OxcDeclaration,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
		Statement,
		TSTypeAnnotation,
		VariableDeclaration,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use oxc_span::SPAN;

use crate::TypeScript::Parse::Type::Fn as Parse_Type;
