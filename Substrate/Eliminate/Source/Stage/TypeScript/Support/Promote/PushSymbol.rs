//! # Eliminate::Stage::TypeScript::Support::Promote::PushSymbol: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::PushSymbol` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Add one local symbol export name once.
pub(super) fn Fn(
	Names: &mut Vec<(SymbolId, String)>,

	Symbol: SymbolId,

	Name: &str,
) {
	match Names.iter().any(|(SymbolID, Each)| {
		*SymbolID == Symbol && Each == Name
	}) {
		true => {},

		false => Names.push((Symbol, Name.to_string())),
	}
}


use super::Fn::Fn as Fn;


use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{
			BindingPattern, Declaration, ExportDefaultDeclarationKind,
			Expression, ModuleExportName, Program, Statement,
		},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
	Span,
};
