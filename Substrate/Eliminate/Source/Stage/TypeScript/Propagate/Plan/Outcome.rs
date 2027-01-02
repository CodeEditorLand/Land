//! # Eliminate::Stage::TypeScript::Propagate::Plan::Outcome: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Enum`: the former `Plan::Outcome` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// The result of one workspace propagation attempt.
pub enum Enum {
	/// Every supplied module's final text after caller propagation.
	Updated(Vec<super::super::Module::ModuleRow>),

	/// The promotions that cannot be propagated, with concrete blockers.
	Blocked(Vec<BlockerRow>),
}


use super::BlockerRow::Struct as BlockerRow;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
