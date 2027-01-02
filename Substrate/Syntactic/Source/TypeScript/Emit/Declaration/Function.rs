//! # Syntactic::TypeScript::Emit::Declaration::Function: OXC-backed named function declaration

/// Print one named function declaration (optional `export`) through OXC.

/// Parameters, return annotation, function body and export wrapper are OXC AST
/// nodes printed through `Emit::Node::Fn`; no declaration text is hand-built.
pub fn Fn<'a>(
	Name: &str,

	Export: bool,

	Params: &[(&str, &str)],

	Return_Type: &str,

	Body: FunctionBody<'a>,

	Allocator: &'a Allocator,
) -> String {
	let Builder = AstBuilder::new(Allocator);

	let Return = Parse_Type(Allocator, Return_Type)
		.unwrap_or_else(|_| panic!("function return type `{Return_Type}` parses"));

	let mut Items: oxc_allocator::Vec<'a, FormalParameter<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for (Param_Name, Param_Type) in Params {
		let Type = Parse_Type(Allocator, Param_Type)
			.unwrap_or_else(|_| panic!("function param type `{Param_Type}` parses"));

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

	let Body = oxc_allocator::Box::new_in(Body, &Allocator);

	let Decl = OxcDeclaration::new_function_declaration(
		SPAN,
		FunctionType::FunctionDeclaration,
		Some(BindingIdentifier::new(
			SPAN,
			Allocator.alloc_str(Name),
			&Builder,
		)),
		false,
		false,
		false,
		None,
		None,
		Parameters,
		Some(TSTypeAnnotation::boxed(SPAN, Return, &Builder)),
		Some(Body),
		&Builder,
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
		BindingIdentifier,
		BindingPattern,
		Declaration as OxcDeclaration,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
		FunctionBody,
		FunctionType,
		Statement,
		TSTypeAnnotation,
	},
	builder::AstBuilder,
};
use oxc_span::SPAN;

use crate::TypeScript::Parse::Type::Fn as Parse_Type;
