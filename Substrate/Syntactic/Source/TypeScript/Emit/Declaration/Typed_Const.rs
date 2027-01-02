//! # Syntactic::TypeScript::Emit::Declaration::Typed_Const: OXC-backed typed const declaration

/// Print one `const <Name>[: <Type>] = <Value>;` declaration (optional `export`).

/// The declaration shell, type annotation and initializer are OXC AST nodes printed
/// through `Emit::Node::Fn`; no declaration or annotation text is hand-built.
pub fn Fn<'a>(
	Name: &str,

	Export: bool,

	Type: Option<&str>,

	Value: Expression<'a>,

	Allocator: &'a Allocator,
) -> String {
	let Builder = AstBuilder::new(Allocator);

	let Annotation = Type.map(|Text| {
		let Parsed = crate::TypeScript::Parse::Type::Fn(Allocator, Text)
			.unwrap_or_else(|_| panic!("MIME const type `{Text}` parses"));

		TSTypeAnnotation::boxed(SPAN, Parsed, &Builder)
	});

	let Declarator = VariableDeclarator::new(
		SPAN,
		BindingPattern::new_binding_identifier(
			SPAN,
			Allocator.alloc_str(Name),
			&Builder,
		),
		Annotation,
		Some(Value),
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
		BindingPattern,
		Declaration as OxcDeclaration,
		Expression,
		Statement,
		TSTypeAnnotation,
		VariableDeclaration,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use oxc_span::SPAN;
