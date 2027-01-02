//! # Eliminate::Stage::TypeScript::Propagate::Plan::ClosureRow: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Plan::ClosureRow` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// One promoted export with the originating promotion that caused it.
#[derive(Clone)]
pub(super) struct Struct {
	pub(super) Module: String,

	pub(super) Export: String,

	pub(super) Origin: PromotionRow,
}


use super::PromotionRow::Struct as PromotionRow;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
