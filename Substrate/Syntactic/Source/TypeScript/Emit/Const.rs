//! # Syntactic::TypeScript::Emit::Const: one OXC-built const declaration

/// Build one `const <Name> = <Value>;` declaration as a typed OXC AST node.
///
/// The caller wraps the returned `Declaration` in an export declaration or
/// converts it to a `Statement` and prints it through `Emit::Node::Fn` /
/// `Emit::Program::Fn`; no generated declaration text is hand-printed.
pub fn Fn<'a>(
	Name:&str,

	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Declaration<'a> {

	let Builder = AstBuilder::new(Allocator);

	let Declarator = VariableDeclarator::new(
		SPAN,

		BindingPattern::new_binding_identifier(
			SPAN,

			Allocator.alloc_str(Name),

			&Builder,
		),

		None,

		Some(Value),

		false,

		&Builder,
	);

	Declaration::new_variable_declaration(
		SPAN,

		VariableDeclarationKind::Const,

		[Declarator],

		false,

		&Builder,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		BindingPattern,
		Declaration,
		Expression,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};

use oxc_span::SPAN;
