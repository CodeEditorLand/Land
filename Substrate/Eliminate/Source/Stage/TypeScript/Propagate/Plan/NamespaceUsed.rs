//! # Eliminate::Stage::TypeScript::Propagate::Plan::NamespaceUsed: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::NamespaceUsed` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// Whether a namespace import binding is referenced anywhere (value or type).
pub(super) fn Fn(Source: &str, ModulePath: &str, Local: &str) -> Option<bool> {
	let Language = crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(
		ModulePath,
	)
	.ok()?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return None,
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Scoping = Semantic.scoping();

	for Each in &Program.body {
		let Statement::ImportDeclaration(Decl) = Each else {
			continue;
		};

		if Decl.import_kind.is_type() || Decl.phase.is_some() {
			continue;
		}

		let Some(Specifiers) = &Decl.specifiers else {
			continue;
		};

		for Specifier in Specifiers {
			if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(
				Namespace,
			) = Specifier
			{
				if Namespace.local.name.as_str() != Local {
					continue;
				}

				let Some(Symbol) = Namespace.local.symbol_id.get() else {
					return Some(false);
				};

				return Some(
					!Scoping.get_resolved_reference_ids(Symbol).is_empty(),
				);
			}
		}
	}

	Some(false)
}


use super::Fn::Fn as Fn;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
