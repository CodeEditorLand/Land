//! # Eliminate::Stage::TypeScript::Propagate::Plan::ApplyImport: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::ApplyImport` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// Promote one imported binding in its caller module.
pub(super) fn Fn(
	Source: &str,

	ModulePath: &str,

	Local: &str,

	SourceSpec: &str,

	Imported: &str,
) -> Result<Applied, String> {
	let Language = match crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(
		ModulePath,
	) {
		Ok(Language) => Language,

		Err(_) => {
			return Err(
				"caller module extension is not a script".to_string()
			);
		},
	};

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(
				"caller module does not parse under its extension".to_string()
			);
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Nodes = Semantic.nodes();

	let Symbol = FindImportSymbol(&Program, Local, SourceSpec, Imported)
		.ok_or_else(|| {
			format!(
				"import binding '{}' from '{}' was not found in the caller module",
				Local, SourceSpec
			)
		})?;

	let Promotion = crate::Stage::TypeScript::Support::Promote::Fn::Fn(
		Source,
		&Program,
		Nodes,
		&Semantic,
		&[crate::Stage::TypeScript::Support::Promote::Entry::Enum::Binding(
			Symbol,
		)],
	);

	if let Some(Why) = Promotion.Blocker {
		return Err(Why);
	}

	if Promotion.Edits.is_empty() {
		return Ok(Applied { Text: None, Exports: Promotion.Exports });
	}

	let Next = crate::Stage::TypeScript::Support::Edit::Apply::Fn(
		Source,
		Promotion.Edits,
	)
	.map_err(|Why| format!("caller edits overlap or refuse: {Why}"))?;

	match crate::Stage::TypeScript::Support::Entry::Parses::Fn(
		&Next, ModulePath,
	) {
		true => Ok(Applied { Text: Some(Next), Exports: Promotion.Exports }),

		false => Err("rewritten caller text does not parse".to_string()),
	}
}


use super::Applied::Struct as Applied;
use super::Fn::Fn as Fn;
use super::FindImportSymbol::Fn as FindImportSymbol;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
