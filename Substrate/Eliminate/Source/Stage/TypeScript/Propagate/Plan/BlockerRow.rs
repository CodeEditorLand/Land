//! # Eliminate::Stage::TypeScript::Propagate::Plan::BlockerRow: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Plan::BlockerRow` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// One concrete refusal of a promotion, naming its originating promotion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The promotion that must be refused when this blocker cannot be fixed.
	pub Origin: PromotionRow,

	/// The caller module that could not be updated.
	pub Module: String,

	/// Concrete description of the unsupported caller shape or rewrite refusal.
	pub Reason: String,
}


use super::PromotionRow::Struct as PromotionRow;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
