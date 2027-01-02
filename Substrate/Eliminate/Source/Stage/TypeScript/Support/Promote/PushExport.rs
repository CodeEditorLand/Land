//! # Eliminate::Stage::TypeScript::Support::Promote::PushExport: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::PushExport` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Add one exported name once.
pub(super) fn Fn(Exports: &mut Vec<String>, Name: &str) {
	match Exports.iter().any(|Each| Each.as_str() == Name) {
		true => {},

		false => Exports.push(Name.to_string()),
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
