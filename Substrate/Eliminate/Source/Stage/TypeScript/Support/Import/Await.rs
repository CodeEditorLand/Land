//! # Eliminate::Stage::TypeScript::Support::Import::Await: direct calls and awaited-call parentheses
//!
//! ## Contract
//!
//! - `Caller(Nodes, RefNodeID, RefSpan) -> Option<(NodeId, Span)>`: the call
//!   node and its span when the reference is that call's direct callee.
//! - `NeedsParens(Nodes, CallNodeID, CallSpan) -> bool`: whether an awaited
//!   call replacement needs parentheses in its parent expression (a member
//!   object, a call or `new` callee, a tagged-template tag, a TypeScript
//!   assertion or non-null operand, an optional chain, a binary, logical,
//!   conditional or unary operand).
//! - `CallsOnly(Nodes, Semantic, Symbol) -> bool`: whether every local
//!   reference to the symbol is a plain call callee through `Caller`; an
//!   export name is an external boundary and is skipped.
//!
//! ## Limits
//!
//! - `Caller` accepts an optional call; its span covers the whole call, so the
//!   awaited replacement remains valid.

/// The call node and span when the read is a direct call callee.
pub(in crate::Stage::TypeScript) fn Caller(
	Nodes: &AstNodes<'_>,

	RefNodeID: NodeId,

	RefSpan: Span,
) -> Option<(NodeId, Span)> {
	let ParentID = Nodes.parent_id(RefNodeID);

	match Nodes.kind(ParentID) {
		AstKind::CallExpression(Call) => {
			match Call.callee.span() == RefSpan {
				true => Some((ParentID, Call.span)),

				false => None,
			}
		},

		_ => None,
	}
}

/// Whether an awaited call replacement needs parentheses in its parent.
pub(in crate::Stage::TypeScript) fn NeedsParens(
	Nodes: &AstNodes<'_>,

	CallNodeID: NodeId,

	CallSpan: Span,
) -> bool {
	let ParentID = Nodes.parent_id(CallNodeID);

	match Nodes.kind(ParentID) {
		AstKind::StaticMemberExpression(Member) => {
			Member.object.span() == CallSpan
		},

		AstKind::ComputedMemberExpression(Member) => {
			Member.object.span() == CallSpan
		},

		AstKind::PrivateFieldExpression(Member) => {
			Member.object.span() == CallSpan
		},

		AstKind::CallExpression(Call) => Call.callee.span() == CallSpan,

		AstKind::NewExpression(New) => New.callee.span() == CallSpan,

		AstKind::TaggedTemplateExpression(Tag) => Tag.tag.span() == CallSpan,

		AstKind::TSAsExpression(Assertion) => {
			Assertion.expression.span() == CallSpan
		},

		AstKind::TSSatisfiesExpression(Assertion) => {
			Assertion.expression.span() == CallSpan
		},

		AstKind::TSTypeAssertion(Assertion) => {
			Assertion.expression.span() == CallSpan
		},

		AstKind::TSNonNullExpression(Assertion) => {
			Assertion.expression.span() == CallSpan
		},

		AstKind::TSInstantiationExpression(Assertion) => {
			Assertion.expression.span() == CallSpan
		},

		AstKind::ChainExpression(_)
		| AstKind::BinaryExpression(_)
		| AstKind::LogicalExpression(_)
		| AstKind::ConditionalExpression(_)
		| AstKind::UnaryExpression(_) => true,

		_ => false,
	}
}

/// Whether every local reference to the symbol is a plain call callee: a read
/// that is not a write, type, member base, constructor target or value escape.
/// A reference that is an export name (`export { F }` or `export default F`)
/// is an external boundary and is skipped.
pub(in crate::Stage::TypeScript) fn CallsOnly(
	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	Symbol: SymbolId,
) -> bool {
	let Scoping = Semantic.scoping();

	for ReferenceID in Scoping.get_resolved_reference_ids(Symbol) {
		let Reference = Scoping.get_reference(*ReferenceID);

		match Reference.is_read()
			&& !Reference.is_write()
			&& !Reference.is_type()
		{
			true => {},

			false => return false,
		}

		let RefSpan = Semantic.reference_span(Reference);

		let RefNodeID = Reference.node_id();

		match crate::Stage::TypeScript::Support::Binding::Exported::Fn(
			Nodes, RefNodeID,
		) {
			false => {},

			true => continue,
		}

		match Caller(Nodes, RefNodeID, RefSpan) {
			Some(_) => {},

			None => return false,
		}
	}

	true
}

use Syntactic::TypeScript::Oxc::{
	Ast::AstKind,
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
	Span,
};