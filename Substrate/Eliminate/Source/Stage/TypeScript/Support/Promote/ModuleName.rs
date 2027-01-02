//! # Eliminate::Stage::TypeScript::Support::Promote::ModuleName: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::ModuleName` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// The text name of one module export name.
pub(super) fn Fn(Name: &ModuleExportName<'_>) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::IdentifierReference(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::StringLiteral(Text) => {
			Some(Text.value.as_str().unwrap_or("").to_string())
		},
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
