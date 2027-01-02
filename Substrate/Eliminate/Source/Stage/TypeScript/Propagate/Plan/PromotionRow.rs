//! # Eliminate::Stage::TypeScript::Propagate::Plan::PromotionRow: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Plan::PromotionRow` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// One promoted export of one normalized module path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Normalized module path key.
	pub Module: String,

	/// Export name, `default` or a named export.
	pub Export: String,
}


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
