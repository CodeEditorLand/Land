//! # Eliminate::Stage::TypeScript::Propagate::Plan::FindImportSymbol: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::FindImportSymbol` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// Find the local import binding symbol for one default or named import.
pub(super) fn Fn(
	Program: &Program<'_>,

	Local: &str,

	SourceSpec: &str,

	Imported: &str,
) -> Option<SymbolId> {
	for Each in &Program.body {
		let Statement::ImportDeclaration(Decl) = Each else {
			continue;
		};

		if Decl.import_kind.is_type() || Decl.phase.is_some() {
			continue;
		}

		if Decl.source.value.as_str() != Some(SourceSpec) {
			continue;
		}

		let Some(Specifiers) = &Decl.specifiers else {
			continue;
		};

		for Specifier in Specifiers {
			match Specifier {
				ImportDeclarationSpecifier::ImportDefaultSpecifier(
					Default,
				) => {
					if Imported == "default"
						&& Default.local.name.as_str() == Local
					{
						return Default.local.symbol_id.get();
					}
				},

				ImportDeclarationSpecifier::ImportSpecifier(Named) => {
					if Named.import_kind.is_type()
						|| Named.local.name.as_str() != Local
					{
						continue;
					}

					match super::super::Scan::ModuleName(&Named.imported) {
						Some(Name) if Name.as_str() == Imported => {
							return Named.local.symbol_id.get();
						},

						_ => {},
					}
				},

				_ => {},
			}
		}
	}

	None
}


use super::Fn::Fn as Fn;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
