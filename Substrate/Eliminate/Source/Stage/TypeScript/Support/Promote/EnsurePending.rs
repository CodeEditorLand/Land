//! # Eliminate::Stage::TypeScript::Support::Promote::EnsurePending: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::EnsurePending` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Record one function to promote unless it is already `async`.
pub(super) fn Fn(
	Pending: &mut Vec<PendingFunction>,

	Nodes: &AstNodes<'_>,

	Source: &str,

	NodeID: NodeId,
) -> Result<(), String> {
	match Pending.iter().any(|Item| Item.NodeID == NodeID) {
		true => return Ok(()),

		false => {},
	}

	let (AlreadyAsync, Span, ReturnType) = match Nodes.kind(NodeID) {
		AstKind::ArrowFunctionExpression(Arrow) => {
			(Arrow.r#async, Arrow.span, Arrow.return_type.as_deref())
		},

		AstKind::Function(Func) => {
			(Func.r#async, Func.span, Func.return_type.as_deref())
		},

		_ => {
			return Err(format!(
				"promotion target at {} is not a function",
				crate::Stage::TypeScript::Support::Import::Identity::At(
					Source,
					Nodes.kind(NodeID).span().start as usize,
				)
			));
		},
	};

	match AlreadyAsync {
		true => return Ok(()),

		false => {},
	}

	let ReturnWrap =
		crate::Stage::TypeScript::Support::Import::Async::ReturnWrap(
			Source, ReturnType,
		);

	Pending.push(PendingFunction { NodeID, Span, ReturnWrap });

	Ok(())
}


use super::PendingFunction::Struct as PendingFunction;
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
