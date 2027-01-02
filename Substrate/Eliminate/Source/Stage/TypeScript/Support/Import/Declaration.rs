//! # Eliminate::Stage::TypeScript::Support::Import::Declaration: the default value import declarations
//!
//! ## Contract
//!
//! - `Fn(Program:&Program) -> Vec<DefaultImport>`: each top-level import
//!   declaration holding exactly one default specifier, imported for value, with
//!   no import phase and no import attributes.
//!
//! ## Limits
//!
//! - A declaration mixing a default specifier with named or namespace specifiers
//!   is not returned; removing it would drop the other bindings.

/// One default value import declaration and the spans the pass edits.
pub(in crate::Stage::TypeScript) struct DefaultImport {
	/// The whole import declaration statement.
	pub Declaration: Span,

	/// The module specifier string literal without its quotes touched.
	pub Source: Span,

	/// The local binding identifier span.
	pub Specifier: Span,
}

/// The default value import declarations of one module.
pub(in crate::Stage::TypeScript) fn Fn(
	Program: &Program<'_>,
) -> Vec<DefaultImport> {
	let mut Imports = Vec::new();

	for Each in &Program.body {
		let Statement::ImportDeclaration(Decl) = Each else {
			continue;
		};

		match Decl.import_kind.is_type()
			|| Decl.phase.is_some()
			|| Decl.with_clause.is_some()
		{
			true => continue,

			false => {},
		}

		let Some(Specifiers) = &Decl.specifiers else {
			continue;
		};

		match Specifiers.len() == 1 {
			true => {},

			false => continue,
		}

		let ImportDeclarationSpecifier::ImportDefaultSpecifier(Default) =
			&Specifiers[0]
		else {
			continue;
		};

		Imports.push(DefaultImport {
			Declaration: Decl.span,

			Source: Decl.source.span,

			Specifier: Default.local.span,
		});
	}

	Imports
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Span,
};
