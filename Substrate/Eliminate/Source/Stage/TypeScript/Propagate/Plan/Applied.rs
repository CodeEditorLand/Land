//! # Eliminate::Stage::TypeScript::Propagate::Plan::Applied: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Plan::Applied` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// One caller module's textual changes and newly promoted exports.
pub(super) struct Struct {
	pub(super) Text: Option<String>,

	pub(super) Exports: Vec<String>,
}


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
